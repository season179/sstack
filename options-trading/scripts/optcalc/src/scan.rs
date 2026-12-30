//! Screens saved quotes for one underlying: long options, vertical spreads, iron condors and iron butterflies.
use crate::calendar::SECOND;
use crate::calendar::{Closes, check_end, day_number, is_session, sessions_after, time_number};
use crate::input::{Kind, LegInput, Settle, Side, TradeInput, check_basics, is_european, too_cheap};
use crate::odds::{OddsInput, Score, odds, recent};
use crate::trade::{Report, analyse};
use crate::{Error, input_error, rounded, rounded_opt};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Quotes this much older than the scan are not from the same moment.
const STALE_AFTER: i64 = 15 * 60 * SECOND;
/// The legs of one trade must be quoted this close together, or their price difference may just be the market moving.
const SAME_MOMENT: i64 = 60 * SECOND;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ScanInput {
    pub underlying: String,
    pub spot: f64,
    /// New York day of the scan, best with its time: "2026-12-29 10:25". Quotes and history are checked against it.
    pub as_of: String,
    pub settle: Settle,
    pub account: f64,
    pub open_risk: f64,
    #[serde(default = "five")]
    pub max_width: f64,
    #[serde(default)]
    pub min_open_interest: f64,
    #[serde(default)]
    pub slip: f64,
    #[serde(default = "three")]
    pub top: usize,
}

fn five() -> f64 {
    5.0
}

fn three() -> usize {
    3
}

#[derive(Debug, Clone, PartialEq)]
struct Quote {
    time: Option<i64>,
    expiry: String,
    kind: Kind,
    strike: f64,
    bid: f64,
    ask: f64,
    iv: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    pub setup: &'static str,
    pub legs: String,
    pub expiry: String,
    pub days: i64,
    #[serde(serialize_with = "rounded")]
    pub max_loss: f64,
    #[serde(serialize_with = "rounded_opt")]
    pub max_win: Option<f64>,
    #[serde(serialize_with = "rounded_opt")]
    pub win_rate_needed: Option<f64>,
    pub implied_by_options: Score,
    pub without_luckiest_moves: Score,
    pub without_past_rise: Score,
    pub with_past_rise: Score,
    pub older_half: Score,
    pub newer_half: Score,
    #[serde(serialize_with = "rounded")]
    pub exit_may_not_fill: f64,
    /// Roughly how many independent past periods the estimate rests on.
    pub separate_windows: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Expiry {
    pub expiry: String,
    pub days: i64,
    /// Trading days, without weekends and full-day US market holidays.
    pub sessions: usize,
    /// Implied volatility at the strike nearest the price: 0.18 means 18%.
    #[serde(serialize_with = "rounded")]
    pub implied_volatility: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Scan {
    #[serde(serialize_with = "rounded_opt")]
    pub recent_volatility: Option<f64>,
    /// Price change over the last 20 sessions: 0.03 means up 3%.
    #[serde(serialize_with = "rounded_opt")]
    pub recent_change: Option<f64>,
    pub expiries: Vec<Expiry>,
    pub quotes_used: usize,
    pub stale_quotes_dropped: Vec<String>,
    /// Two different quotes for one option at the same time, so neither can be trusted.
    pub conflicting_quotes_dropped: Vec<String>,
    pub unusable_quotes_dropped: usize,
    pub combinations: usize,
    pub fit_both_limits: usize,
    /// Average above zero without the past rise or the luckiest moves.
    pub positive_average: usize,
    pub best: Vec<Candidate>,
    pub notes: Vec<String>,
}

struct Chain {
    quotes: Vec<Quote>,
    stale: Vec<String>,
    conflicting: Vec<String>,
    unusable: usize,
    timed: bool,
}

fn read_chain(text: &str, input: &ScanInput) -> Result<Chain, Error> {
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let header: Vec<String> = lines
        .next()
        .unwrap_or("")
        .split(',')
        .map(|h| h.to_lowercase().replace(|c: char| c.is_whitespace() || "_\"\u{feff}".contains(c), ""))
        .collect();
    // Two columns for one thing: nothing says which is right.
    let column = |names: &[&str]| -> Result<Option<usize>, Error> {
        let mut found = header.iter().enumerate().filter(|(_, h)| names.contains(&h.as_str())).map(|(i, _)| i);
        let first = found.next();
        if found.next().is_some() {
            return input_error(format!("chain: more than one {:?} column. Keep the right one", names[0]));
        }
        Ok(first)
    };
    // Only a column called exactly iv will do. "IV (%)" has other units, and rank, percentile and change are
    // different figures, so never guess from a similar name or suggest renaming one.
    let need = |name: &str| {
        column(&[name])?.ok_or_else(|| {
            let hint = if name == "iv" {
                ". It must be each option's own implied volatility as a fraction: 18% is 0.18, so divide percentages by 100. IV rank, percentile and change are different figures and must not be used"
            } else {
                ""
            };
            Error::Input(format!("chain: no {name:?} column. Needs expiry,type,strike,bid,ask,iv{hint}"))
        })
    };
    let (expiry, kind, strike) = (need("expiry")?, need("type")?, need("strike")?);
    let (bid, ask, iv) = (need("bid")?, need("ask")?, need("iv")?);
    let (time, interest) =
        (column(&["quotetime", "quotetimeet", "quotetime(et)", "quote-time"])?, column(&["openinterest"])?);
    // An unknown time column must not pass for no times at all: that would let old quotes in.
    if time.is_none()
        && let Some(other) = header.iter().find(|h| h.contains("time"))
    {
        return input_error(format!(
            "chain: is {other:?} the time of the quote? If so name it quote_time, in New York time. If not, remove it"
        ));
    }
    let ticker = column(&["underlying"])?;
    if input.min_open_interest > 0.0 && interest.is_none() {
        return input_error("minOpenInterest needs an open_interest column in the chain");
    }

    // One row per quote. `None` marks a quote that cannot be traded, but whose time still counts.
    let mut rows: Vec<(Option<i64>, String, Option<Quote>)> = Vec::new();
    let mut percent = false;
    // Contracts listed without a time, as exports do when there is no market. None of their prices can be trusted.
    let mut untimed: HashSet<String> = HashSet::new();
    for (i, line) in lines.enumerate() {
        let cells: Vec<&str> = line.split(',').map(str::trim).collect();
        let bad = |what: &str| Error::Input(format!("chain: data row {}: bad {what}: {line}", i + 1));
        if cells.len() != header.len() {
            return Err(bad("number of columns"));
        }
        if ticker.is_some_and(|t| cells[t] != input.underlying) {
            return Err(bad("underlying"));
        }
        let kind = match cells[kind].to_lowercase().as_str() {
            "put" | "p" => Kind::Put,
            "call" | "c" => Kind::Call,
            _ => return Err(bad("type")),
        };
        if !day_number(cells[expiry]).is_some_and(is_session) {
            return Err(bad("expiry, or the market is closed that day"));
        }
        let value = |c: usize| cells[c].parse::<f64>().ok().filter(|v| v.is_finite() && *v > 0.0);
        let Some(strike) = value(strike) else { return Err(bad("strike")) };
        let label = format!("{} {} {strike}", cells[expiry], name(kind));
        if time.is_some_and(|t| cells[t].is_empty()) {
            untimed.insert(label);
            continue;
        }
        let quoted = time.map(|t| time_number(cells[t]).ok_or_else(|| bad("quote time"))).transpose()?;
        let quote = value(bid).zip(value(ask)).zip(value(iv)).map(|((bid, ask), iv)| Quote {
            time: quoted,
            expiry: cells[expiry].into(),
            kind,
            strike,
            bid,
            ask,
            iv,
        });
        percent |= quote.as_ref().is_some_and(|q| q.iv >= 5.0);
        let least = input.min_open_interest;
        let traded = interest.is_none_or(|c| least <= 0.0 || cells[c].parse::<f64>().is_ok_and(|v| v >= least));
        rows.push((quoted, label, quote.filter(|q| traded && believable(q, input))));
    }

    rows.retain(|r| !untimed.contains(&r.1));

    let (today, now) = moment(&input.as_of)?;
    // "10:25" covers the whole minute, and "10:25:07" the whole second.
    let covers = match input.as_of.len() {
        ..=16 => 60 * SECOND,
        17..=19 => SECOND,
        _ => 1,
    };
    let latest_allowed = now.map(|t| t + covers - 1);
    let newest = rows.iter().filter_map(|r| r.0).max();
    if let Some(newest) = newest {
        if newest.div_euclid(86_400 * SECOND) != today {
            return Err(Error::Quotes(format!("the newest quote is not from {}, the day in asOf", input.as_of)));
        }
        if latest_allowed.is_some_and(|now| newest > now) {
            return Err(Error::Quotes(format!("some quotes are later than asOf ({})", input.as_of)));
        }
    }
    let cutoff = now.or(newest).map(|t| t - STALE_AFTER);
    let mut chain = Chain {
        quotes: Vec::new(),
        stale: Vec::new(),
        conflicting: Vec::new(),
        unusable: untimed.len(),
        timed: newest.is_some(),
    };
    let mut latest: HashMap<&str, Option<i64>> = HashMap::new();
    for (quoted, label, _) in &rows {
        let entry = latest.entry(label).or_insert(*quoted);
        *entry = (*entry).max(*quoted);
    }
    let (mut order, mut current) = (Vec::new(), HashMap::<&str, Vec<&Option<Quote>>>::new());
    for (quoted, label, quote) in &rows {
        if *quoted < latest[label.as_str()] || quoted.zip(cutoff).is_some_and(|(m, c)| m < c) {
            chain.stale.push(label.clone());
            continue;
        }
        let same = current.entry(label).or_insert_with(|| {
            order.push(label);
            Vec::new()
        });
        if !same.contains(&quote) {
            same.push(quote);
        }
    }
    for label in order {
        match current[label.as_str()].as_slice() {
            [Some(q)] => chain.quotes.push(q.clone()),
            [None] => chain.unusable += 1,
            _ => chain.conflicting.push(label.clone()),
        }
    }
    if percent && chain.quotes.is_empty() {
        return input_error("chain: iv must be a fraction (18% is 0.18)");
    }
    Ok(chain)
}

/// Day number and, if given, time number of `asOf`.
fn moment(as_of: &str) -> Result<(i64, Option<i64>), Error> {
    let time = if as_of.len() > 10 { time_number(as_of).map(Some) } else { Some(None) };
    match as_of.get(0..10).and_then(day_number).zip(time) {
        Some(found) => Ok(found),
        None => input_error("asOf must be New York time such as \"2026-12-29 10:25\", or just the date"),
    }
}

/// Drops quotes nobody could trade on: crossed, dearer than the most the option can pay,
/// or offered well below what exercising at once would bring.
fn believable(q: &Quote, input: &ScanInput) -> bool {
    let ceiling = if q.kind == Kind::Call { input.spot } else { q.strike };
    let bargain = !is_european(&input.underlying) && too_cheap(q.kind, q.strike, q.ask, input.spot);
    (0.01..5.0).contains(&q.iv) && q.bid <= q.ask && q.ask < ceiling && !bargain
}

fn name(kind: Kind) -> &'static str {
    if kind == Kind::Put { "put" } else { "call" }
}

/// Two decimals, or four when the price has them, so the text never hides what was used.
fn price_text(price: f64) -> String {
    let short = format!("{price:.2}");
    if short.parse::<f64>().is_ok_and(|s| (s - price).abs() < 1e-9) { short } else { format!("{price:.4}") }
}

/// Setup name and its legs.
type Combination<'a> = (&'static str, Vec<(Side, &'a Quote)>);

/// Every long option, vertical and equal-width iron condor within `max_width`, and how many were skipped because
/// their legs were not quoted together.
fn combinations(quotes: &[Quote], max_width: f64) -> (Vec<Combination<'_>>, usize) {
    let together = |a: &Quote, b: &Quote| a.time.zip(b.time).is_none_or(|(a, b)| (a - b).abs() <= SAME_MOMENT);
    let mut apart = 0;
    let mut all: Vec<Combination> = Vec::new();
    let (mut put_credits, mut call_credits) = (Vec::new(), Vec::new());
    for a in quotes {
        all.push((if a.kind == Kind::Put { "long put" } else { "long call" }, vec![(Side::Buy, a)]));
        for b in quotes.iter().filter(|b| b.expiry == a.expiry && b.kind == a.kind && b.strike != a.strike) {
            if (a.strike - b.strike).abs() > max_width + 1e-9 {
                continue;
            }
            if !together(a, b) {
                apart += 1;
                continue;
            }
            let setup = match (a.kind, b.strike > a.strike) {
                (Kind::Put, true) => "bull put spread",
                (Kind::Put, false) => "bear put spread",
                (Kind::Call, true) => "bull call spread",
                (Kind::Call, false) => "bear call spread",
            };
            match setup {
                "bull put spread" => put_credits.push((a, b)),
                "bear call spread" => call_credits.push((a, b)),
                _ => {}
            }
            all.push((setup, vec![(Side::Buy, a), (Side::Sell, b)]));
        }
    }
    for &(long_put, short_put) in &put_credits {
        for &(long_call, short_call) in &call_credits {
            let same_width =
                ((short_put.strike - long_put.strike) - (long_call.strike - short_call.strike)).abs() < 1e-9;
            if long_put.expiry == long_call.expiry && same_width && short_put.strike <= short_call.strike {
                let legs = [long_put, short_put, short_call, long_call];
                if legs.iter().any(|a| legs.iter().any(|b| !together(a, b))) {
                    apart += 1;
                    continue;
                }
                all.push((
                    if short_put.strike < short_call.strike { "iron condor" } else { "iron butterfly" },
                    vec![
                        (Side::Buy, long_put),
                        (Side::Sell, short_put),
                        (Side::Sell, short_call),
                        (Side::Buy, long_call),
                    ],
                ));
            }
        }
    }
    (all, apart)
}

pub fn scan(input: &ScanInput, chain: &str, closes: &Closes) -> Result<Scan, Error> {
    check_basics(
        &input.underlying,
        input.settle,
        [("spot", input.spot), ("account", input.account)],
        [("openRisk", input.open_risk), ("slip", input.slip)],
    )?;
    let (today, _) = moment(&input.as_of)?;
    if !is_session(today) {
        return input_error(format!("the market is closed on {}", &input.as_of[..10]));
    }
    if !(input.max_width > 0.0 && input.top > 0) {
        return input_error("maxWidth and top must be above 0");
    }
    if let Some(end) = &closes.end {
        check_end(end, today)?;
    }
    let chain = read_chain(chain, input)?;
    if chain.quotes.is_empty() {
        return Err(Error::Quotes("no usable quotes in the chain".into()));
    }
    let mut expiries: Vec<Expiry> = Vec::new();
    for q in &chain.quotes {
        if expiries.iter().any(|e| e.expiry == q.expiry) {
            continue;
        }
        let distance = |q: &&Quote| (q.strike - input.spot).abs();
        let same = chain.quotes.iter().filter(|o| o.expiry == q.expiry);
        let nearest = same.min_by(|a, b| distance(a).total_cmp(&distance(b))).unwrap_or(q);
        expiries.push(Expiry {
            expiry: q.expiry.clone(),
            days: day_number(&q.expiry).unwrap_or(today) - today,
            sessions: sessions_after(today, day_number(&q.expiry).unwrap_or(today)),
            implied_volatility: nearest.iv,
        });
    }
    expiries.sort_by(|a, b| a.expiry.cmp(&b.expiry));
    let conditions = recent(&closes.prices);
    let (combos, apart) = combinations(&chain.quotes, input.max_width);
    let (mut problems, mut no_estimate) = (Vec::<String>::new(), 0);
    let (combined, mut fit, mut positive) = (combos.len(), 0, 0);
    let mut found = Vec::new();
    for (setup, legs) in combos {
        let expiry = &legs[0].1.expiry;
        let last = day_number(expiry).unwrap_or(today);
        let (days, sessions) = (last - today, sessions_after(today, last));
        if sessions < if input.settle == Settle::Close { 2 } else { 1 } {
            continue; // must be closed today, or expires today: nothing here can estimate that
        }
        let trade = TradeInput {
            underlying: input.underlying.clone(),
            spot: input.spot,
            expiry: Some(expiry.clone()),
            settle: input.settle,
            legs: legs
                .iter()
                .map(|(side, q)| LegInput {
                    side: *side,
                    kind: q.kind,
                    strike: q.strike,
                    price: if *side == Side::Buy { q.ask } else { q.bid },
                    qty: 1,
                    expiry: None,
                })
                .collect(),
            net: None,
            typical_win: None,
            account: input.account,
            open_risk: input.open_risk,
            win_rate: None,
            slip: input.slip,
            stock_or_etf: false,
        };
        let report = match analyse(trade.clone()) {
            Ok(Report::SameExpiry(r)) => r,
            Err(Error::Quotes(_)) => continue, // cannot win after costs, or the two quotes disagree
            Err(e) => return Err(e),
            Ok(Report::Calendar(_)) => continue,
        };
        if !(report.limits.fits_per_trade_limit && report.limits.fits_total_limit) {
            continue;
        }
        fit += 1;
        let sold: Vec<f64> = legs.iter().filter(|(s, _)| *s == Side::Sell).map(|(_, q)| q.iv).collect();
        let iv = if sold.is_empty() { legs[0].1.iv } else { sold.iter().sum::<f64>() / sold.len() as f64 };
        // Closing sells at the bid and buys at the ask again, so it gives up half of each quote's width.
        let half_widths: f64 = legs.iter().map(|(_, q)| (q.ask - q.bid) / 2.0 * 100.0).sum();
        let exit_cost = if input.settle == Settle::Close { half_widths } else { 0.0 };
        let request = OddsInput {
            trade,
            iv,
            days: days as f64,
            sessions,
            closes: closes.prices.clone(),
            closes_end: closes.end.clone(),
            exit_cost,
        };
        let o = match odds(request) {
            Ok(o) => o,
            Err(Error::Input(why)) => {
                no_estimate += 1;
                if !problems.contains(&why) {
                    problems.push(why);
                }
                continue;
            }
            Err(e) => return Err(e),
        };
        let h = o.history;
        if h.without_luckiest_moves.average > 0.0 {
            positive += 1;
        }
        let text = |(side, q): &(Side, &Quote)| {
            let (verb, price) = if *side == Side::Buy { ("buy", q.ask) } else { ("sell", q.bid) };
            format!("{verb} {} {} at {}", q.strike, name(q.kind), price_text(price))
        };
        found.push(Candidate {
            setup,
            legs: legs.iter().map(text).collect::<Vec<_>>().join(", "),
            expiry: expiry.clone(),
            days,
            max_loss: report.max_loss,
            max_win: report.max_win,
            win_rate_needed: o.win_rate_needed,
            implied_by_options: o.implied_by_options,
            without_luckiest_moves: h.without_luckiest_moves,
            without_past_rise: h.without_past_rise,
            with_past_rise: h.with_past_rise,
            older_half: h.older_half,
            newer_half: h.newer_half,
            exit_may_not_fill: o.exit_may_not_fill,
            separate_windows: o.separate_windows,
        });
    }
    if found.is_empty() && !problems.is_empty() {
        return input_error(problems.swap_remove(0));
    }
    let worth = |c: &Candidate| c.without_luckiest_moves.average / c.max_loss;
    found.sort_by(|a, b| worth(b).total_cmp(&worth(a)));
    found.truncate(input.top);

    let mut notes = vec![
        format!(
            "Best of {fit} by average without the past rise or luckiest moves, divided by maximum loss. The best of many looks good partly by luck."
        ),
        if input.settle == Settle::Close {
            "Estimates close on the last session before expiry at model prices, paying half of each quote's width again. exitMayNotFill is the share of past moves where that would break the closing limit; those count as the full loss. Not screened: calendars, 1-2-1 butterflies, events, dividends.".into()
        } else {
            "Estimates hold to cash settlement. Not screened: 1-2-1 butterflies, events.".into()
        },
    ];
    if no_estimate > 0 {
        notes.push(format!("No estimate for {no_estimate} that fit the limits: {}", problems.join("; ")));
    }
    if apart > 0 {
        notes.push(format!("Skipped {apart} combinations whose legs were quoted over a minute apart."));
    }
    if chain.timed && input.as_of.len() == 10 {
        notes.push("asOf has no time, so quotes were only compared with the newest one.".into());
    }
    if closes.end.is_none() {
        notes.push(
            "The closes have no dates. Check by hand that they are daily and stop at the session before the scan."
                .into(),
        );
    }
    if !chain.timed {
        notes.push(
            "The chain has no quote_time column, so old quotes could not be detected. Check them by hand.".into(),
        );
    }
    Ok(Scan {
        recent_volatility: conditions.map(|c| c.0),
        recent_change: conditions.map(|c| c.1),
        expiries,
        quotes_used: chain.quotes.len(),
        stale_quotes_dropped: chain.stale,
        conflicting_quotes_dropped: chain.conflicting,
        unusable_quotes_dropped: chain.unusable,
        combinations: combined,
        fit_both_limits: fit,
        positive_average: positive,
        best: found,
        notes,
    })
}
