//! Estimated win rate and average result for a same-expiry trade held to its planned end:
//! cash settlement, or a close on the last session before expiry.
use crate::calendar::{check_end, day_number, is_session, sessions_after};
use crate::input::{Settle, TradeInput};
use crate::trade::{Report, Trade, analyse};
use crate::{Error, input_error, rounded, rounded_opt};
use serde::{Deserialize, Serialize};

const LOOKBACK: usize = 20;
const FEWEST_WINDOWS: usize = 250;
/// One in this many past moves is removed to see whether the profit rests on a handful of rare events.
const LUCKIEST_ONE_IN: usize = 50;
/// Implied volatility this many times the recent kind is a percentage typed as a fraction, which is 100 times too big.
const PERCENT_MISTAKE: f64 = 25.0;
/// A past move is skipped when the market was this many times quieter than now: resizing it would invent a crash.
const QUIETEST: f64 = 10.0;
/// A resized move this many typical spreads above the middle is treated as a freak.
const FREAK: f64 = 6.0;
/// When freak rises shift the average move by this many typical spreads, they decide the estimate, so there is none.
const FREAK_SHIFT: f64 = 0.05;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct OddsInput {
    pub trade: TradeInput,
    /// Implied volatility near the sold strike: 0.18 means 18%.
    pub iv: f64,
    /// Calendar days to expiry.
    pub days: f64,
    /// Trading days to expiry.
    pub sessions: usize,
    /// Daily closes, oldest first, adjusted for splits and dividends.
    #[serde(default)]
    pub closes: Vec<f64>,
    /// Date of the last close, when the history file has dates.
    #[serde(skip)]
    pub closes_end: Option<String>,
    /// Dollars lost crossing the quotes when closing. Estimates only: it does not change the maximum loss.
    #[serde(default)]
    pub exit_cost: f64,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Score {
    #[serde(serialize_with = "rounded")]
    pub win_rate: f64,
    #[serde(serialize_with = "rounded")]
    pub average: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct History {
    pub with_past_rise: Score,
    pub without_past_rise: Score,
    /// Also without the moves that paid this trade best: 2% of them, or one whole holding period if that is more.
    pub without_luckiest_moves: Score,
    pub older_half: Score,
    pub newer_half: Score,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Odds {
    #[serde(serialize_with = "rounded")]
    pub max_loss: f64,
    pub implied_by_options: Score,
    pub history: History,
    /// Average winning and losing results without the past rise, and the win rate those two need.
    #[serde(serialize_with = "rounded_opt")]
    pub usual_win: Option<f64>,
    #[serde(serialize_with = "rounded_opt")]
    pub usual_loss: Option<f64>,
    /// `null` when the history holds no win or no loss, because then it says nothing about this.
    #[serde(serialize_with = "rounded_opt")]
    pub win_rate_needed: Option<f64>,
    #[serde(serialize_with = "rounded")]
    pub typical_move: f64,
    #[serde(serialize_with = "rounded")]
    pub recent_volatility: f64,
    #[serde(serialize_with = "rounded")]
    pub implied_volatility: f64,
    /// Share of those moves where closing would cost more than `neverPayMoreToClose` allows. They count as the full loss.
    #[serde(serialize_with = "rounded")]
    pub exit_may_not_fill: f64,
    /// `null` means the closes had no dates, so nothing checked that they are recent or daily.
    pub closes_end: Option<String>,
    pub windows: usize,
    /// Roughly how many of those windows do not overlap.
    pub separate_windows: usize,
    pub note: &'static str,
}

/// How many of the best results to remove. One event touches every window that contains it, which is as many as the
/// days held.
fn lucky(windows: usize, held: usize) -> usize {
    windows.div_ceil(LUCKIEST_ONE_IN).max(held)
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

fn median(sorted: &[f64]) -> f64 {
    let half = sorted.len() / 2;
    if sorted.len() % 2 == 1 { sorted[half] } else { (sorted[half - 1] + sorted[half]) / 2.0 }
}

/// Average rise over the moves, or nothing when a few freak rises decide it. Removing an average that one event
/// created would push every other day down and make bought puts look brilliant.
fn steady_rise(moves: &[f64]) -> Option<f64> {
    let average = |ceiling: f64| mean(&moves.iter().map(|m| m.min(ceiling).exp()).collect::<Vec<_>>()).ln();
    let mut sorted = moves.to_vec();
    sorted.sort_by(f64::total_cmp);
    let middle = median(&sorted);
    let mut gaps: Vec<f64> = moves.iter().map(|m| (m - middle).abs()).collect();
    gaps.sort_by(f64::total_cmp);
    // 1.4826 turns the median gap of a bell curve into its standard deviation.
    let spread = if median(&gaps) > 0.0 { 1.4826 * median(&gaps) } else { deviation(moves) };
    let rise = average(f64::INFINITY);
    (rise - average(middle + FREAK * spread) <= FREAK_SHIFT * spread).then_some(rise)
}

fn deviation(values: &[f64]) -> f64 {
    let m = mean(values);
    (values.iter().map(|v| (v - m).powi(2)).sum::<f64>() / (values.len() - 1) as f64).sqrt()
}

/// Yearly volatility and percentage price change over the last 20 sessions, if there is enough history.
pub(crate) fn recent(closes: &[f64]) -> Option<(f64, f64)> {
    let last = closes.get(closes.len().checked_sub(LOOKBACK + 1)?..)?;
    let daily: Vec<f64> = last.windows(2).map(|c| (c[1] / c[0]).ln()).collect();
    Some((deviation(&daily) * 252f64.sqrt(), last[LOOKBACK] / last[0] - 1.0))
}

pub fn odds(input: OddsInput) -> Result<Odds, Error> {
    let OddsInput { trade, iv, days, sessions, closes, closes_end, exit_cost } = input;
    // Also refuses uncovered trades and impossible quotes.
    let Report::SameExpiry(report) = analyse(trade.clone())? else {
        return input_error("calendars and diagonals cannot be estimated here");
    };
    let trade = Trade::new(trade)?;
    if !(0.01..5.0).contains(&iv) {
        return input_error(format!("iv must be a fraction (18% is 0.18), received {iv}"));
    }
    if days <= 0.0 || days.fract() != 0.0 || sessions == 0 {
        return input_error("days and sessions must be whole numbers above 0");
    }
    if let Some((end, expiry)) = closes_end.as_deref().zip(day_number(&trade.legs[0].expiry)) {
        let today = expiry - days as i64;
        check_end(end, today)?;
        if !is_session(today) || !is_session(expiry) {
            return input_error("the market is closed on the expiry date, or on the day that many days before it");
        }
        let expected = sessions_after(today, expiry);
        if sessions != expected {
            return input_error(format!(
                "sessions must be {expected}: the trading days in those {days} calendar days, without weekends and holidays"
            ));
        }
    }
    if sessions as f64 > days {
        return input_error(format!(
            "sessions ({sessions}) are trading days, so they cannot exceed calendar days ({days})"
        ));
    }
    if exit_cost < 0.0 {
        return input_error("exitCost must be 0 or more");
    }
    if iv * (days / 365.0).sqrt() > 1.5 {
        return input_error("iv and days are too large together for this estimate");
    }
    // Closed on the last session before expiry, a trade still has one session of time value in it.
    let closed_early = trade.input.settle == Settle::Close;
    if !closed_early && exit_cost > 0.0 {
        return input_error("exitCost must be 0 for \"cash\": settlement has no closing order");
    }
    if closed_early && sessions < 2 {
        return input_error("a trade that must close before expiry day needs at least 2 sessions");
    }
    let held = sessions - usize::from(closed_early);
    if closes.iter().any(|c| *c <= 0.0) {
        return input_error("every close must be above 0");
    }
    // Enough windows must be left once the luckiest are removed.
    let enough = |windows: usize| windows - lucky(windows, held) >= FEWEST_WINDOWS;
    let windows = (FEWEST_WINDOWS + held..).find(|w| enough(*w)).unwrap_or(usize::MAX);
    let needed = LOOKBACK + held + windows;
    if closes.len() < needed {
        return input_error(format!(
            "needs at least {needed} daily closes, received {}. With less history, report \"no estimate\"",
            closes.len()
        ));
    }
    let spot = trade.input.spot;
    // XSP is one tenth of the S&P 500, so either history fits. Only percentage moves matter.
    let newest = closes[closes.len() - 1];
    let fits = |scale: f64| (newest / (spot * scale) - 1.0).abs() <= 0.1;
    if !(fits(1.0) || trade.input.underlying == "XSP" && fits(10.0)) {
        return input_error(format!(
            "the last close {newest} is over 10% from spot {spot}: wrong ticker, stale data or newest first"
        ));
    }

    let daily: Vec<f64> = closes.windows(2).map(|c| (c[1] / c[0]).ln()).collect();
    let volatility = |i: usize| deviation(&daily[i - LOOKBACK..i]); // the 20 sessions up to close i
    let now = volatility(daily.len());
    // Each past move, resized from the volatility of its day to today's.
    let moves: Vec<f64> = (LOOKBACK..closes.len() - held)
        .filter_map(|i| {
            let then = volatility(i);
            (then > 0.0 && then * QUIETEST >= now).then(|| (closes[i + held] / closes[i]).ln() * now / then)
        })
        .collect();
    if now <= 0.0 || moves.len() < windows {
        return input_error(
            "too few past moves to compare: the closes barely move, or did for long stretches. Report \"no estimate\"",
        );
    }
    let recent = now * 252f64.sqrt();
    if iv > PERCENT_MISTAKE * recent {
        return input_error(format!(
            "iv {iv} means {:.0}% a year, but the price has recently moved at {:.1}%. iv must be a fraction (2.5% is 0.025). If it is right, report \"no estimate\"",
            iv * 100.0,
            recent * 100.0
        ));
    }
    let Some(rise) = steady_rise(&moves) else {
        return input_error(
            "a few freak rises in the closes decide this estimate. Check for a wrong price or an unadjusted split; if they are real, report \"no estimate\"",
        );
    };
    // Volatility to expiry, split between the time held and the session left when closing early.
    let to_expiry = iv * (days / 365.0).sqrt();
    let left = if closed_early { to_expiry / (sessions as f64).sqrt() } else { 0.0 };
    let ahead = to_expiry * (held as f64 / sessions as f64).sqrt();
    let result = |price: f64| trade.result_with_time(price, left, exit_cost).0;
    let score = |results: &[f64]| Score {
        win_rate: results.iter().filter(|r| **r > 0.0).count() as f64 / results.len() as f64,
        average: mean(results),
    };
    let risen: Vec<f64> = moves.iter().map(|m| result(spot * m.exp())).collect();
    let flat: Vec<f64> = moves.iter().map(|m| result(spot * (m - rise).exp())).collect();
    let (older, newer) = flat.split_at(flat.len() / 2);
    let mut ranked = flat.clone();
    ranked.sort_by(f64::total_cmp);
    let unfilled =
        moves.iter().filter(|m| !trade.result_with_time(spot * (*m - rise).exp(), left, exit_cost).1).count();
    let kept = ranked.len() - lucky(ranked.len(), held);
    let (losses, wins) = ranked.split_at(ranked.partition_point(|r| *r <= 0.0));
    let usual_win = (!wins.is_empty()).then(|| mean(wins));
    let usual_loss = (!losses.is_empty()).then(|| -mean(losses));

    Ok(Odds {
        max_loss: report.max_loss,
        implied_by_options: implied(&result, spot, ahead),
        history: History {
            with_past_rise: score(&risen),
            without_past_rise: score(&flat),
            without_luckiest_moves: score(&ranked[..kept]),
            older_half: score(older),
            newer_half: score(newer),
        },
        usual_win,
        usual_loss,
        win_rate_needed: usual_win.zip(usual_loss).map(|(w, l)| l / (w + l)),
        typical_move: deviation(&moves),
        recent_volatility: now * 252f64.sqrt(),
        implied_volatility: iv,
        exit_may_not_fill: unfilled as f64 / moves.len() as f64,
        closes_end,
        windows: moves.len(),
        separate_windows: moves.len() / held,
        note: if trade.input.typical_win.is_some() {
            "Does NOT match the plan: typicalWin was ignored. This is for holding to the planned last day."
        } else if closed_early {
            "Estimates for closing on the last session before expiry at model prices. Profit targets, stops and early assignment are not modelled."
        } else {
            "Estimates for holding to cash settlement. Earlier exits are not modelled."
        },
    })
}

/// What the option's own volatility implies, with no average rise. A model, not a market probability.
fn implied(result: &impl Fn(f64) -> f64, spot: f64, width: f64) -> Score {
    let (mut mass, mut won, mut total) = (0.0, 0.0, 0.0);
    for step in -4000..=4000 {
        let z = f64::from(step) * 0.002;
        let weight = (-z * z / 2.0).exp();
        let r = result(spot * (width * z - width * width / 2.0).exp());
        mass += weight;
        total += weight * r;
        if r > 0.0 {
            won += weight;
        }
    }
    Score { win_rate: won / mass, average: total / mass }
}

#[cfg(test)]
mod tests {
    use super::{median, steady_rise};

    #[test]
    fn medians() {
        assert_eq!(median(&[1.0, 2.0, 9.0]), 2.0);
        assert_eq!(median(&[1.0, 2.0, 5.0, 9.0]), 3.5);
    }

    #[test]
    fn one_move_may_shift_the_average_by_a_twentieth_of_a_typical_spread() {
        // Moves of 1% and 3%: the middle is 2%, the spread 1.4826%. Worked by hand, one freak among 1,000 may reach 0.63.
        let with = |freak: f64| {
            let mut moves: Vec<f64> = (0..1000).map(|i| if i % 2 == 0 { 0.01 } else { 0.03 }).collect();
            moves[500] = freak;
            steady_rise(&moves)
        };
        assert!(with(0.58).is_some_and(|rise| (0.02..0.022).contains(&rise)));
        assert_eq!(with(0.68), None);
    }
}
