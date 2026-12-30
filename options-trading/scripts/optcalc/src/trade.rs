//! Worst case, best case, fees and limits for one trade.
use crate::fees::{COMMISSION_FREE_UP_TO, leg_fee};
use crate::input::{Kind, Leg, Settle, Side, TradeInput, is_european, too_cheap};
use crate::{Error, input_error, rounded, rounded_all, rounded_opt};
use serde::Serialize;

/// Shares of the account. The reasons are in references/risk.md.
const PER_TRADE_LIMIT: f64 = 0.03;
const TOTAL_LIMIT: f64 = 0.10;
/// Closing sale charges are counted for moves of up to 40% either way.
const CRASH: f64 = 0.6;
const JUMP: f64 = 1.4;

/// How many identical spreads the legs make: 2 for 2-by-2, 1 for a 1-2-1 butterfly.
/// Brokers quote the price of one.
fn spreads(legs: &[Leg]) -> f64 {
    fn common(a: u32, b: u32) -> u32 {
        if b == 0 { a } else { common(b, a % b) }
    }
    f64::from(legs.iter().map(|l| l.qty).fold(0, common))
}

pub struct Trade {
    pub input: TradeInput,
    pub legs: Vec<Leg>,
    /// Dollars received (+) or paid (-) on entry, before fees.
    cash: f64,
    open_fee: f64,
    /// Least the legs can be worth together at expiry, in dollars. Same expiry only.
    worst_payoff: f64,
}

impl Trade {
    pub fn new(input: TradeInput) -> Result<Self, Error> {
        let legs = input.checked_legs()?;
        if input.net.is_some() && legs.len() == 1 {
            return input_error("net is the price of a whole spread. For a single option, put its price on the leg");
        }
        let cash = match input.net {
            Some(net) => net * 100.0 * spreads(&legs),
            None => -legs.iter().map(|l| l.signed_qty() * l.price * 100.0).sum::<f64>(),
        };
        if input.net.is_none() && !is_european(&input.underlying) {
            let cheap = |l: &&Leg| l.side == Side::Buy && too_cheap(l.kind, l.strike, l.price, input.spot);
            if let Some(l) = legs.iter().find(cheap) {
                return Err(Error::Quotes(format!(
                    "buying the {} option at {} costs less than exercising it at once would bring. Use a quote and a spot price from the same moment",
                    l.strike, l.price
                )));
            }
        }
        // A spread fills at one price for all legs, split between them in ways we cannot know beforehand, so
        // assume every leg pays commission.
        let least = if input.net.is_some() || legs.len() > 1 { COMMISSION_FREE_UP_TO + 0.01 } else { 0.0 };
        let open_fee = legs.iter().map(|l| leg_fee(l.side, l.price.max(least), l.qty)).sum();
        let mut trade = Trade { input, legs, cash, open_fee, worst_payoff: 0.0 };
        // The payoff is a straight line between strikes and never falls beyond the last one in a covered trade.
        let corners = trade.legs.iter().map(|l| l.strike).chain([0.0]);
        trade.worst_payoff = corners.map(|p| trade.payoff(p)).fold(f64::INFINITY, f64::min);
        Ok(trade)
    }

    /// Closing fees for the worse of a 40% fall or jump. Either can happen before a break-even close.
    fn close_reserve(&self) -> f64 {
        let spot = self.input.spot;
        self.close_fee(spot * CRASH).max(self.close_fee(spot * JUMP))
    }

    /// The most a same-expiry trade can lose, with every fee.
    fn max_loss(&self) -> f64 {
        -(self.cash + self.worst_payoff) + self.open_fee + self.close_reserve() + self.input.slip
    }

    /// Dollars the legs are worth together with the underlying at `price`.
    fn payoff(&self, price: f64) -> f64 {
        self.legs.iter().map(|l| l.signed_qty() * l.intrinsic(price) * 100.0).sum()
    }

    /// As `result_at`, but closed while the options still have time value: `left` is the volatility to expiry
    /// and `exit_cost` the dollars given up crossing the quotes.
    /// The second value is false when that close would break `never_pay_more_to_close`. The order would then go
    /// unfilled, and the result returned is the full maximum loss.
    pub fn result_with_time(&self, price: f64, left: f64, exit_cost: f64) -> (f64, bool) {
        let worth: f64 = self.legs.iter().map(|l| l.signed_qty() * l.value(price, left) * 100.0).sum();
        let worth = worth - exit_cost;
        if worth < self.worst_payoff - 1e-6 {
            return (-self.max_loss(), false);
        }
        (self.cash + worth - self.open_fee - self.close_fee(price) - self.input.slip, true)
    }

    pub fn is_calendar(&self) -> bool {
        self.legs.iter().any(|l| l.expiry != self.legs[0].expiry)
    }

    /// The exit price is unknown, so reserve commission on every leg plus the sale charge on what
    /// each option would be worth with the underlying at `price`.
    fn close_fee(&self, price: f64) -> f64 {
        if self.input.settle == Settle::Cash {
            return 0.0;
        }
        let price = price.clamp(self.input.spot * CRASH, self.input.spot * JUMP);
        let fee = |l: &Leg| {
            let flipped = if l.side == Side::Sell { Side::Buy } else { Side::Sell };
            leg_fee(flipped, l.intrinsic(price).max(COMMISSION_FREE_UP_TO + 0.01), l.qty)
        };
        self.legs.iter().map(fee).sum()
    }

    /// Dollars made or lost, after all costs, if every leg is settled at `price`. Same expiry only.
    pub fn result_at(&self, price: f64) -> f64 {
        self.cash + self.payoff(price) - self.open_fee - self.close_fee(price) - self.input.slip
    }

    fn net_contracts(&self, kind: Kind) -> f64 {
        self.legs.iter().filter(|l| l.kind == kind).map(Leg::signed_qty).sum()
    }

    fn entry(&self) -> Entry {
        if self.cash >= 0.0 { Entry::Credit(Dollars(self.cash)) } else { Entry::Debit(Dollars(-self.cash)) }
    }

    fn fees(&self, close: f64) -> Fees {
        let in_max_loss = self.open_fee + self.close_reserve();
        Fees { open: self.open_fee, close, total: self.open_fee + close, in_max_loss }
    }

    fn limits(&self, max_loss: f64) -> Limits {
        let (per_trade, total) = (self.input.account * PER_TRADE_LIMIT, self.input.account * TOTAL_LIMIT);
        Limits {
            per_trade_limit: per_trade,
            fits_per_trade_limit: max_loss <= per_trade,
            total_limit: total,
            fits_total_limit: self.input.open_risk + max_loss <= total,
            account_after_full_loss: self.input.account - max_loss,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Dollars(#[serde(serialize_with = "rounded")] pub f64);

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Entry {
    Credit(Dollars),
    Debit(Dollars),
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Fees {
    /// At today's price. The next two are the same basis.
    #[serde(serialize_with = "rounded")]
    pub open: f64,
    #[serde(serialize_with = "rounded")]
    pub close: f64,
    #[serde(serialize_with = "rounded")]
    pub total: f64,
    /// Fees counted in `max_loss`: opening, plus closing after the worse of a 40% fall or jump.
    #[serde(serialize_with = "rounded")]
    pub in_max_loss: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Limits {
    #[serde(serialize_with = "rounded")]
    pub per_trade_limit: f64,
    pub fits_per_trade_limit: bool,
    #[serde(serialize_with = "rounded")]
    pub total_limit: f64,
    pub fits_total_limit: bool,
    #[serde(serialize_with = "rounded")]
    pub account_after_full_loss: f64,
}

#[derive(Debug, Serialize)]
pub struct Move {
    #[serde(rename = "move")]
    pub label: &'static str,
    #[serde(serialize_with = "rounded")]
    pub price: f64,
    #[serde(serialize_with = "rounded")]
    pub result: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SameExpiry {
    pub entry: Entry,
    pub fees: Fees,
    #[serde(serialize_with = "rounded")]
    pub max_loss: f64,
    /// `null` when a bought call leaves the win uncapped.
    #[serde(serialize_with = "rounded_opt")]
    pub max_win: Option<f64>,
    pub win_is_uncapped: bool,
    #[serde(flatten)]
    pub limits: Limits,
    /// The next four treat every trade as either this win or the full loss.
    #[serde(serialize_with = "rounded_opt")]
    pub win_used: Option<f64>,
    #[serde(serialize_with = "rounded_opt")]
    pub wins_to_recover_one_loss: Option<f64>,
    #[serde(serialize_with = "rounded_opt")]
    pub break_even_win_rate: Option<f64>,
    #[serde(serialize_with = "rounded_opt")]
    pub average_if_win_or_full_loss: Option<f64>,
    /// Per share for one spread. Paying more than this to close loses more than `max_loss`.
    #[serde(serialize_with = "rounded")]
    pub never_pay_more_to_close: f64,
    #[serde(serialize_with = "rounded_all")]
    pub break_even_prices: Vec<f64>,
    pub if_settled_at: Vec<Move>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Calendar {
    pub kind: &'static str,
    pub entry: Entry,
    pub fees: Fees,
    #[serde(serialize_with = "rounded")]
    pub max_loss: f64,
    pub max_win: &'static str,
    #[serde(flatten)]
    pub limits: Limits,
    pub never_pay_more_to_close: f64,
    pub only_if: String,
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Report {
    SameExpiry(SameExpiry),
    Calendar(Calendar),
}

pub fn analyse(input: TradeInput) -> Result<Report, Error> {
    let trade = Trade::new(input)?;
    if trade.is_calendar() {
        calendar(&trade).map(Report::Calendar)
    } else {
        same_expiry(&trade).map(Report::SameExpiry)
    }
}

/// A later-expiring bought option caps the loss at the debit only when its strike is at least as
/// good as the sold one, and only on American-style options (stocks and ETFs).
fn calendar(t: &Trade) -> Result<Calendar, Error> {
    let unsafe_trade = |m: &str| Err(Error::Unsafe(m.into()));
    let shape = "different expiries need exactly one bought and one sold option of the same type and size";
    let [a, b] = t.legs.as_slice() else { return unsafe_trade(shape) };
    let (bought, sold) = if a.side == Side::Buy { (a, b) } else { (b, a) };
    if bought.side == sold.side || bought.kind != sold.kind || bought.qty != sold.qty {
        return unsafe_trade(shape);
    }
    if bought.expiry <= sold.expiry {
        return unsafe_trade("the bought option must expire after the sold one");
    }
    let worse = match bought.kind {
        Kind::Call => bought.strike > sold.strike,
        Kind::Put => bought.strike < sold.strike,
    };
    if worse {
        // Assigned after a big move, the bought option covers all but the gap between the strikes.
        let gap = (bought.strike - sold.strike).abs() * 100.0 * f64::from(sold.qty);
        let loss = gap - t.cash + t.open_fee + t.close_reserve() + t.input.slip;
        return Err(Error::Unsafe(format!(
            "the bought strike is worse than the sold strike, so this can lose about ${loss:.2} including fees, not just the debit"
        )));
    }
    if is_european(&t.input.underlying) {
        return unsafe_trade(
            "on index options the later option can be worth less than the sooner one, so the loss is not capped at the debit",
        );
    }
    if !t.input.stock_or_etf {
        return input_error(
            "calendars and diagonals need \"stockOrEtf\": true. Confirm it first: index options are not capped this way",
        );
    }
    if t.input.typical_win.is_some() || t.input.win_rate.is_some() {
        return input_error(
            "typicalWin and winRate do not apply to calendars: only the maximum loss can be worked out",
        );
    }
    if t.cash >= 0.0 {
        return Err(Error::Quotes("a calendar should cost money".into()));
    }
    let close = t.close_reserve();
    let max_loss = -t.cash + t.open_fee + close + t.input.slip;
    Ok(Calendar {
        kind: "calendar or diagonal",
        entry: t.entry(),
        fees: t.fees(close),
        max_loss,
        max_win: "unknown: depends on the later option when you close",
        limits: t.limits(max_loss),
        never_pay_more_to_close: 0.0,
        only_if: format!("both legs are closed together before {}, without paying to close", sold.expiry),
    })
}

fn same_expiry(t: &Trade) -> Result<SameExpiry, Error> {
    let spot = t.input.spot;
    let calls_open = t.net_contracts(Kind::Call);
    if calls_open < 0.0 || t.net_contracts(Kind::Put) < 0.0 {
        return Err(Error::Unsafe("a sold option is not covered by a bought one".into()));
    }
    // Between these prices the result is a straight line, bar cents of sale charge, so the extremes sit on them.
    let mut points = vec![0.0, spot * CRASH, spot * JUMP];
    points.extend(t.legs.iter().map(|l| l.strike));
    points.sort_by(f64::total_cmp);
    points.dedup();
    let results: Vec<f64> = points.iter().map(|&p| t.result_at(p)).collect();
    let worst_payoff = t.worst_payoff;
    if t.input.settle == Settle::Close && worst_payoff > 1e-6 {
        return Err(Error::Unsafe(format!(
            "these legs are always worth at least ${worst_payoff:.2} at expiry, and closing for less than that would lose more than any maximum shown here. Use out-of-the-money strikes instead"
        )));
    }
    let max_loss = t.max_loss();
    let highest = results.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let max_win = (calls_open == 0.0).then_some(highest);

    if max_loss <= 0.0 {
        return Err(Error::Quotes("this trade could never lose, so a quote or unit is wrong".into()));
    }
    if max_win.is_some_and(|w| w <= 0.0) {
        return Err(Error::Quotes("this trade could never win after costs. If the quotes are right, skip it".into()));
    }
    if let (Some(typical), Some(most)) = (t.input.typical_win, max_win)
        && typical > most
    {
        return input_error(format!("typicalWin {typical} is above the maximum win {most:.2}"));
    }

    let mut break_even_prices: Vec<f64> = points
        .windows(2)
        .zip(results.windows(2))
        .filter(|(_, r)| (r[0] < 0.0) != (r[1] < 0.0))
        .map(|(p, r)| {
            // Halving finds the exact price even where a sale charge bends the line.
            let (mut low, mut high) = (p[0], p[1]);
            for _ in 0..60 {
                let middle = (low + high) / 2.0;
                if (t.result_at(middle) < 0.0) == (r[0] < 0.0) { low = middle } else { high = middle }
            }
            high
        })
        .collect();
    let (last_point, last_result) = (points[points.len() - 1], results[results.len() - 1]);
    if calls_open > 0.0 && last_result < 0.0 {
        break_even_prices.push(last_point - last_result / (100.0 * calls_open));
    }

    // A bought put's best case is a price of zero, which is no guide to a normal win.
    let win = t.input.typical_win.or(max_win.filter(|_| t.net_contracts(Kind::Put) == 0.0));
    let moves = [
        ("crash -40%", 0.6),
        ("-10%", 0.9),
        ("-5%", 0.95),
        ("unchanged", 1.0),
        ("+5%", 1.05),
        ("+10%", 1.1),
        ("jump +40%", 1.4),
    ];
    Ok(SameExpiry {
        entry: t.entry(),
        fees: t.fees(t.close_fee(spot)),
        max_loss,
        max_win,
        win_is_uncapped: max_win.is_none(),
        limits: t.limits(max_loss),
        win_used: win,
        wins_to_recover_one_loss: win.map(|w| max_loss / w),
        break_even_win_rate: win.map(|w| max_loss / (w + max_loss)),
        average_if_win_or_full_loss: win.zip(t.input.win_rate).map(|(w, rate)| rate * w - (1.0 - rate) * max_loss),
        never_pay_more_to_close: (-worst_payoff).max(0.0) / 100.0 / spreads(&t.legs),
        break_even_prices,
        if_settled_at: moves
            .iter()
            .map(|&(label, k)| Move { label, price: spot * k, result: t.result_at(spot * k) })
            .collect(),
    })
}
