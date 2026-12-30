//! Cases an independent reviewer used to break earlier versions. Each expected value is worked out here by hand.
use optcalc::Error;
use optcalc::calendar::{Closes, read_closes, sessions_between};
use optcalc::input::TradeInput;
use optcalc::odds::{Odds, odds};
use optcalc::scan::{Scan, ScanInput, scan};
use optcalc::trade::{Report, SameExpiry, analyse};
use serde_json::{Value, json};

const FEE: f64 = 1.4075; // one contract, with commission, before the sale charge

fn leg(side: &str, kind: &str, strike: f64, price: f64, qty: u32) -> Value {
    json!({"side": side, "type": kind, "strike": strike, "price": price, "qty": qty})
}

fn trade(ticker: &str, spot: f64, settle: &str, legs: Value) -> Value {
    json!({"underlying": ticker, "spot": spot, "expiry": "2027-02-19", "settle": settle, "account": 5000, "openRisk": 0, "legs": legs})
}

fn run(input: &Value) -> Result<Report, Error> {
    analyse(TradeInput::from_json(&input.to_string())?)
}

#[track_caller]
fn same(input: &Value) -> SameExpiry {
    match run(input) {
        Ok(Report::SameExpiry(r)) => r,
        other => panic!("expected a report, got {other:?}"),
    }
}

/// Steady up and down days of 1%, so every 20-day volatility is the same.
fn steady(days: usize, last: f64) -> Vec<f64> {
    let mut c = vec![100.0];
    for i in 0..days {
        c.push(c[i] * f64::exp(if i % 2 == 0 { 0.01 } else { -0.01 }));
    }
    let end = c[days];
    c.iter().map(|x| x * last / end).collect()
}

#[test]
fn legs_with_a_guaranteed_value_are_refused_unless_cash_settled() {
    // Worth at least $1,000 at expiry, so a $990 close would lose $10 more than the "worst" payoff.
    let guts = |ticker, settle| {
        trade(ticker, 100.0, settle, json!([leg("buy", "call", 95.0, 5.7, 1), leg("buy", "put", 105.0, 5.7, 1)]))
    };
    let e = run(&guts("IWM", "close")).expect_err("refused");
    assert!(e.exit_code() == 3 && e.to_string().contains("at least $1000.00"), "{e}");
    let held = same(&guts("XSP", "cash"));
    assert!((held.max_loss - (1140.0 - 1000.0 + 2.0 * FEE)).abs() < 1e-6);
    assert_eq!(held.never_pay_more_to_close, 0.0);
}

#[test]
fn a_flat_close_after_a_big_rally_stays_inside_the_stated_loss() {
    let r = same(&trade(
        "SPY",
        600.0,
        "close",
        json!([leg("buy", "call", 600.0, 10.0, 1), leg("sell", "call", 602.0, 8.56, 1)]),
    ));
    // Up to a 40% rally: sell one leg and buy back the other for the same price.
    for price in [1.0, 50.0, 210.0, 240.0] {
        let sale = |p: f64| (p * 0.00206).max(0.01);
        let loss = 144.0 + 4.0 * FEE + sale(8.56) + sale(price);
        assert!(loss <= r.max_loss + 1e-9, "{loss} exceeds {}", r.max_loss);
    }
    assert!(!r.limits.fits_per_trade_limit && r.max_loss < 150.2);
}

#[test]
fn a_spread_quote_assumes_every_leg_pays_commission() {
    let mut t =
        trade("XSP", 682.0, "cash", json!([leg("buy", "call", 687.0, 0.84, 2), leg("sell", "call", 694.0, 0.10, 2)]));
    t["openRisk"] = json!(350.6);
    t["net"] = json!(-0.73);
    // The same $0.73 could be filled as 0.84 and 0.11, where both legs pay.
    let per_leg = 0.99 + 0.4 + 2.0 * 0.2175;
    let r = same(&t);
    assert!((r.max_loss - (146.0 + 2.0 * per_leg + 0.01)).abs() < 0.001, "{}", r.max_loss);
    assert!(!r.limits.fits_total_limit);
}

#[test]
fn the_break_even_price_really_breaks_even() {
    // The sale charge changes slope between the strikes and zero, which bent the old answer by over a dollar.
    let r = same(&trade(
        "SPY",
        600.0,
        "close",
        json!([leg("buy", "put", 600.0, 12.94, 1), leg("sell", "put", 599.0, 12.0, 1)]),
    ));
    let result = |s: f64| {
        let (bought, sold) = ((600.0 - s).max(0.0), (599.0 - s).max(0.0));
        100.0 * (bought - sold - 0.94) - 4.0 * FEE - 12.0 * 0.00206 - (bought * 0.00206).max(0.01)
    };
    for p in &r.break_even_prices {
        assert!(result(*p).abs() < 1e-6, "{p} gives {}", result(*p));
    }
    assert_eq!(r.break_even_prices.len(), 2);
}

#[test]
fn a_calendar_needs_a_confirmed_stock_or_fund() {
    let calendar = |ticker: &str, confirmed: Option<bool>| {
        let mut legs = json!([leg("sell", "put", 100.0, 1.5, 1), leg("buy", "put", 100.0, 2.5, 1)]);
        legs[0]["expiry"] = json!("2027-01-15");
        let mut t = trade(ticker, 100.0, "close", legs);
        if let Some(c) = confirmed {
            t["stockOrEtf"] = json!(c);
        }
        run(&t)
    };
    assert_eq!(calendar("MXACW", Some(true)).expect_err("index").exit_code(), 3);
    for unsure in [None, Some(false)] {
        let e = calendar("IWM", unsure).expect_err("not confirmed");
        assert!(e.exit_code() == 2 && e.to_string().contains("stockOrEtf"), "{e}");
    }
    let Ok(Report::Calendar(c)) = calendar("IWM", Some(true)) else { panic!("a confirmed fund is fine") };
    assert_eq!(c.never_pay_more_to_close, 0.0);
}

fn estimate(trade: Value, closes: &[f64], extra: Value) -> Result<Odds, Error> {
    let mut input = json!({"trade": trade, "iv": 0.2, "days": 30, "sessions": 21, "closes": closes});
    for (k, v) in extra.as_object().expect("object") {
        input[k] = v.clone();
    }
    odds(serde_json::from_value(input).expect("parses"))
}

/// Black-Scholes with no interest, integrating the payoff directly.
fn fair_put(spot: f64, strike: f64, width: f64) -> f64 {
    let (mut mass, mut total) = (0.0, 0.0);
    for i in -8000..=8000 {
        let z = f64::from(i) * 0.001;
        let w = (-z * z / 2.0).exp();
        mass += w;
        total += w * (strike - spot * (width * z - width * width / 2.0).exp()).max(0.0);
    }
    total / mass
}

#[test]
fn an_early_close_is_estimated_at_the_early_close() {
    let closes = steady(1000, 100.0);
    let put = |settle| trade("XSP", 100.0, settle, json!([leg("buy", "put", 100.0, 2.0, 1)]));
    // A fairly priced option keeps its average value over time, so closing early changes only the fees.
    let worth = 100.0 * fair_put(100.0, 100.0, 0.2 * (30.0f64 / 365.0).sqrt());
    let held = estimate(put("cash"), &closes, json!({})).expect("odds");
    let early = estimate(put("close"), &closes, json!({})).expect("odds");
    assert!((held.implied_by_options.average - (worth - 200.0 - FEE)).abs() < 0.01);
    assert!((early.implied_by_options.average - (worth - 200.0 - 2.0 * FEE - 0.01)).abs() < 0.01);
    // With a session of time value left, fewer closes are exactly worthless, so results differ from expiry.
    assert!(early.implied_by_options.win_rate != held.implied_by_options.win_rate);
    let crossing = estimate(put("close"), &closes, json!({"exitCost": 7})).expect("odds");
    // Crossing costs the full $7, except where the put is worth less than that and is left to expire.
    let lost = early.implied_by_options.average - crossing.implied_by_options.average;
    assert!(lost > 3.0 && lost < 7.0, "{lost}");
    assert_eq!(crossing.max_loss, early.max_loss);
    // Over 20 sessions these closes go nowhere, so removing their rise changes nothing.
    assert!((early.history.with_past_rise.average - early.history.without_past_rise.average).abs() < 1e-6);
    assert!(early.note.contains("last session before expiry") && held.note.contains("settlement"));
    // 1001 closes, less the 20-day look-back, less the sessions held: 20 when closed early, 21 when not.
    assert_eq!((early.windows, held.windows), (961, 960));
    assert_eq!((early.separate_windows, held.separate_windows), (48, 45));

    assert!(
        estimate(put("close"), &closes, json!({"sessions": 1})).expect_err("no").to_string().contains("2 sessions")
    );
    assert!(estimate(put("cash"), &closes, json!({"sessions": 1})).is_ok());
    assert!(estimate(put("close"), &closes, json!({"exitCost": -1})).is_err());
    assert!(estimate(put("close"), &closes, json!({"iv": 4.0, "days": 730})).is_err());
    assert!(estimate(put("close"), &closes, json!({"iv": 1.4})).is_ok(), "high volatility over a month is fine");
}

#[test]
fn time_value_matches_an_independent_integration() {
    let input =
        trade("XSP", 100.0, "cash", json!([leg("buy", "put", 100.0, 2.0, 1), leg("buy", "call", 100.0, 2.0, 1)]));
    let legs = TradeInput::from_json(&input.to_string()).expect("parses").checked_legs().expect("legs");
    for width in [0.0125, 0.1, 0.3, 0.6] {
        for spot in [70.0, 95.0, 100.0, 110.0, 150.0] {
            let put = fair_put(spot, 100.0, width);
            assert!((legs[0].value(spot, width) - put).abs() < 1e-3, "put at {spot}, width {width}");
            assert!((legs[1].value(spot, width) - (put + spot - 100.0)).abs() < 1e-3, "call at {spot}, width {width}");
        }
    }
}

/// https://www.nyse.com/markets/hours-calendars, read 30 December 2026. Its Independence Day entries for 2028 and
/// 2029 say 5 July, but the weekdays and early closes it gives fit 4 July, which is used here.
const CLOSED: [&str; 29] = [
    "2027-01-01",
    "2027-01-18",
    "2027-02-15",
    "2027-03-26",
    "2027-05-31",
    "2027-06-18",
    "2027-07-05",
    "2027-09-06",
    "2027-11-25",
    "2027-12-24",
    "2028-01-17",
    "2028-02-21",
    "2028-04-14",
    "2028-05-29",
    "2028-06-19",
    "2028-07-04",
    "2028-09-04",
    "2028-11-23",
    "2028-12-25",
    "2029-01-01",
    "2029-01-15",
    "2029-02-19",
    "2029-03-30",
    "2029-05-28",
    "2029-06-19",
    "2029-07-04",
    "2029-09-03",
    "2029-11-22",
    "2029-12-25",
];

#[test]
fn market_holidays_match_the_exchange_calendar() {
    let mut weekday = 4; // 1 January 2027 is a Friday, counting Monday as 0
    let mut closed = 0;
    for year in 2027..=2029 {
        let february = if year % 4 == 0 { 29 } else { 28 };
        for (month, days) in [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31].into_iter().enumerate() {
            for day in 1..=days {
                let date = format!("{year}-{:02}-{day:02}", month + 1);
                // An account of $1 rejects every trade early, which keeps this quick.
                let result = scan_rows(&GOOD.replace("2027-01-08", &date), None, json!({"account": 1}));
                let refused = result.is_err_and(|e| e.to_string().contains("bad expiry"));
                assert_eq!(refused, weekday > 4 || CLOSED.contains(&date.as_str()), "{date}");
                closed += usize::from(refused && weekday <= 4);
                weekday = (weekday + 1) % 7;
            }
        }
    }
    assert_eq!(closed, CLOSED.len());
}

#[test]
fn a_dead_calm_stretch_cannot_invent_a_profit() {
    let mut closes = steady(1000, 100.0);
    for (i, c) in closes.iter_mut().enumerate().take(61).skip(40) {
        *c = 93.5 + (i % 2) as f64 * 0.004;
    }
    let put = trade("XSP", 100.0, "cash", json!([leg("buy", "put", 99.5, 0.8, 1)]));
    let r = estimate(put, &closes, json!({"days": 2, "sessions": 1})).expect("odds");
    let h = r.history;
    // One-day moves are about 1%, so nothing near the old five-figure "average" is possible.
    for score in [h.with_past_rise, h.without_past_rise, h.without_luckiest_moves, h.older_half] {
        assert!(score.average.abs() < 100.0, "{h:?}");
    }
    assert!(r.windows < 980 && r.windows > 950, "only the calm windows are skipped: {}", r.windows);
}

#[test]
fn no_losses_in_the_history_means_no_required_win_rate() {
    let far = trade("XSP", 100.0, "cash", json!([leg("sell", "put", 70.0, 0.2, 1), leg("buy", "put", 69.0, 0.05, 1)]));
    let r = estimate(far, &steady(1000, 100.0), json!({"days": 2, "sessions": 1})).expect("odds");
    assert!(r.usual_win.is_some() && r.usual_loss.is_none() && r.win_rate_needed.is_none());
    assert_eq!(r.history.without_past_rise.win_rate, 1.0);
}

#[test]
fn index_history_must_be_the_index_itself_or_ten_times_xsp() {
    let put = |ticker| trade(ticker, 100.0, "close", json!([leg("buy", "put", 100.0, 2.0, 1)]));
    for (last, fine) in [(100.0, true), (1000.0, true), (1090.0, true), (1110.0, false), (267.0, false), (40.0, false)]
    {
        assert_eq!(estimate(put("XSP"), &steady(500, last), json!({})).is_ok(), fine, "{last}");
    }
    assert!(estimate(put("SPY"), &steady(500, 1000.0), json!({})).is_err());
}

const HEADER: &str = "quote_time,expiry,type,strike,bid,ask,iv\n";
const GOOD: &str = "2026-12-29 10:25,2027-01-08,put,99,0.80,0.82,0.19\n";

fn scan_rows(rows: &str, history_end: Option<&str>, extra: Value) -> Result<Scan, Error> {
    let mut input = json!({"underlying": "IWM", "spot": 100, "asOf": "2026-12-29 10:25", "settle": "close", "account": 5000, "openRisk": 0});
    for (k, v) in extra.as_object().expect("object") {
        input[k] = v.clone();
    }
    let input: ScanInput = serde_json::from_value(input).expect("parses");
    let closes = Closes { prices: steady(1000, 100.0), end: history_end.map(String::from) };
    scan(&input, &format!("{HEADER}{rows}"), &closes)
}

#[track_caller]
fn refused(result: Result<Scan, Error>, code: u8, why: &str) {
    let e = result.expect_err("should be refused");
    assert!(e.exit_code() == code && e.to_string().contains(why), "wanted {code} {why:?}, got {e}");
}

#[test]
fn a_scan_never_sees_prices_from_its_own_day_or_later() {
    assert!(scan_rows(GOOD, Some("2026-12-28"), json!({})).is_ok());
    refused(scan_rows(GOOD, Some("2026-12-29"), json!({})), 2, "must stop before");
    refused(scan_rows(GOOD, Some("2026-12-30"), json!({})), 2, "must stop before");
    // Thursday 24 December was the session before Monday the 28th.
    refused(scan_rows(GOOD, Some("2026-12-24"), json!({})), 2, "1 trading day(s) too early");
    refused(scan_rows(GOOD, Some("2026-12-22"), json!({})), 2, "3 trading day(s) too early");
    let monday = GOOD.replace("12-29", "12-28");
    assert!(scan_rows(&monday, Some("2026-12-24"), json!({"asOf": "2026-12-28 10:25"})).is_ok(), "over Christmas");
    refused(scan_rows(GOOD, Some("2026-12-24"), json!({"asOf": "2026-12-27"})), 2, "market is closed");
    let undated = scan_rows(GOOD, None, json!({})).expect("scans");
    assert!(undated.notes.iter().any(|n| n.contains("no dates")));
}

#[test]
fn quotes_must_be_from_the_moment_of_the_scan() {
    let ok = |rows: &str, extra: Value| scan_rows(rows, Some("2026-12-28"), extra);
    refused(ok(&GOOD.replace("12-29", "12-28"), json!({})), 4, "newest quote is not from");
    refused(ok(&GOOD.replace("10:25", "10:26"), json!({})), 4, "later than asOf");
    refused(ok(&GOOD.replace("10:25", "10:09"), json!({})), 4, "no usable quotes");
    assert_eq!(ok(&GOOD.replace("10:25", "10:10"), json!({})).expect("15 minutes").quotes_used, 1);
    // Without a time in asOf, age is judged against the newest quote.
    assert_eq!(ok(&GOOD.replace("10:25", "10:09"), json!({"asOf": "2026-12-29"})).expect("scans").quotes_used, 1);
    for time in [
        "2026-12-29x10:25",
        "2026-12-29 99:88",
        "2026-12-29 24:00",
        "2026-12-29 10:60",
        "2026-12-29 10:25:60",
        "2026-12-29 10:25:nonsense",
        "2026-12-29 10:25:07Z",
        "2026-12-29 10:25:07.",
        "2026-12-29 10:25:07:01",
        "2026-12-29 1025",
        "2026-12-29",
        "2026-12-29 10:2",
        "2026-12-29 10:25x",
    ] {
        refused(ok(&GOOD.replace("2026-12-29 10:25", time), json!({})), 2, "bad quote time");
    }
    for time in ["10:25:30", "10:25:59", "10:25:07.123", "10:10:00"] {
        assert!(ok(&GOOD.replace("10:25", time), json!({})).is_ok(), "{time}");
    }
    refused(ok(&GOOD.replace("10:25", "10:09:59"), json!({})), 4, "no usable quotes");
    refused(ok(&GOOD.replace("10:25", "10:25:31"), json!({"asOf": "2026-12-29 10:25:30"})), 4, "later than asOf");
    assert!(ok(&GOOD.replace(" 10:25", "T10:25"), json!({})).is_ok());
    for as_of in ["2026-11-31", "2026-12-29 25:00", "2026-12-29 ", "29 Dec 2026", ""] {
        refused(ok(GOOD, json!({"asOf": as_of})), 2, "asOf must be");
    }
}

#[test]
fn only_the_latest_quote_for_an_option_counts() {
    let ok = |rows: &str| scan_rows(rows, Some("2026-12-28"), json!({}));
    let older = GOOD.replace("10:25", "10:17").replace("0.80,0.82", "0.30,0.32");
    for rows in [format!("{older}{GOOD}"), format!("{GOOD}{older}")] {
        let r = ok(&rows).expect("scans");
        assert_eq!((r.quotes_used, r.stale_quotes_dropped.len()), (1, 1));
        assert!(r.best[0].legs.contains("0.82"));
    }
    // An empty newer quote replaces an older good one, rather than letting it through.
    let gone = GOOD.replace("0.80", "0");
    let r = ok(&format!("{older}{gone}{}", GOOD.replace(",99,", ",98,"))).expect("scans");
    assert_eq!((r.quotes_used, r.unusable_quotes_dropped, r.stale_quotes_dropped.len()), (1, 1, 1));
    assert_eq!(ok(&format!("{GOOD}{GOOD}")).expect("scans").quotes_used, 1);
    // Two answers at the same time: neither is trusted, and the rest of the chain still counts.
    for other in [GOOD.replace("0.82", "0.83"), GOOD.replace("0.19", "0.30"), gone] {
        for rows in [format!("{GOOD}{other}"), format!("{other}{GOOD}")] {
            refused(ok(&rows), 4, "no usable quotes");
            let r = ok(&format!("{rows}{}", GOOD.replace(",99,", ",98,"))).expect("scans");
            assert_eq!((r.quotes_used, r.conflicting_quotes_dropped.len()), (1, 1));
        }
    }
}

#[test]
fn a_quote_too_good_to_be_true_is_dropped() {
    let row = |kind: &str, strike: f64, ask: f64| {
        format!("2026-12-29 10:25,2027-01-08,{kind},{strike},{},{ask},0.19\n", ask - 0.02)
    };
    let used = |extra_row: String| {
        let r = scan_rows(&format!("{GOOD}{extra_row}"), Some("2026-12-28"), json!({})).expect("scans");
        (r.quotes_used, r.unusable_quotes_dropped)
    };
    // Exercising brings $6 at once.
    assert_eq!(used(row("call", 94.0, 5.99)), (1, 1));
    assert_eq!(used(row("call", 94.0, 6.0)), (2, 0));
    assert_eq!(used(row("put", 106.0, 5.99)), (1, 1));
    assert_eq!(used(row("put", 106.0, 6.0)), (2, 0));
    // XSP cannot be exercised early, so a small discount is normal there.
    let input = json!({"underlying": "XSP", "settle": "cash"});
    let r = scan_rows(&row("put", 106.0, 5.7), Some("2026-12-28"), input).expect("scans");
    assert_eq!(r.quotes_used, 1);
}

#[test]
fn a_scan_checks_its_own_input_before_looking_for_trades() {
    let ok = |rows: &str, extra: Value| scan_rows(rows, Some("2026-12-28"), extra);
    refused(ok(GOOD, json!({"account": -1})), 2, "account must be above 0");
    refused(ok(GOOD, json!({"openRisk": -2})), 2, "openRisk must be 0 or more");
    refused(ok(GOOD, json!({"settle": "cash"})), 2, "only XSP");
    refused(ok(GOOD, json!({"minOpenInterest": 100})), 2, "open_interest column");
    // 1 January 2027 is a market holiday and 9 January a Saturday.
    for closed in ["2027-01-01", "2027-01-09"] {
        refused(ok(&GOOD.replace("2027-01-08", closed), json!({})), 2, "bad expiry");
    }
    // One unusable volatility drops that quote, not the whole scan.
    let r = ok(&format!("{GOOD}{}", GOOD.replace(",99,", ",98,").replace("0.19", "0.005")), json!({})).expect("scans");
    assert_eq!((r.quotes_used, r.unusable_quotes_dropped), (1, 1));
    // Expiring tomorrow means closing today, which cannot be estimated.
    let r = ok(&GOOD.replace("2027-01-08", "2026-12-30"), json!({})).expect("scans");
    assert_eq!((r.combinations, r.fit_both_limits, r.best.len()), (1, 0, 0));
    let r = ok(&GOOD.replace("2027-01-08", "2026-12-31"), json!({})).expect("scans");
    assert_eq!(r.fit_both_limits, 1);
}

/// 2026-12-29 prices from the saved IWM chain: every close costs more than the $1 limit once the quotes are crossed.
#[test]
fn an_exit_the_rules_forbid_counts_as_the_full_loss() {
    let legs = json!([
        leg("buy", "put", 256.0, 3.31, 1),
        leg("sell", "put", 257.0, 3.51, 1),
        leg("sell", "call", 257.0, 13.66, 1),
        leg("buy", "call", 258.0, 13.08, 1)
    ]);
    let t = trade("IWM", 267.21, "close", legs);
    let limit = same(&t);
    assert_eq!(limit.never_pay_more_to_close, 1.0);
    let r = estimate(t, &steady(1000, 267.21), json!({"iv": 0.224, "days": 38, "sessions": 26, "exitCost": 20}))
        .expect("odds");
    assert_eq!(r.exit_may_not_fill, 1.0);
    let worst = -r.history.without_luckiest_moves.average;
    assert!(worst <= limit.max_loss + 1e-9 && worst > limit.max_loss - 1.0, "{worst} against {}", limit.max_loss);
    assert_eq!(r.implied_by_options.win_rate, 0.0);

    let free = estimate(
        trade("XSP", 100.0, "cash", json!([leg("buy", "put", 100.0, 2.0, 1)])),
        &steady(1000, 100.0),
        json!({"exitCost": 15}),
    );
    assert!(free.expect_err("settlement has no exit").to_string().contains("exitCost must be 0"));
}

#[test]
fn no_estimate_loses_more_than_the_stated_maximum() {
    let mut state: u64 = std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(20_261_230);
    let mut random = |low: f64, high: f64| {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        low + (high - low) * ((state >> 33) as f64 / f64::from(1u32 << 31))
    };
    // Lively prices, so trades end everywhere from worthless to far past the strikes.
    let mut closes = vec![100.0];
    for i in 0..700 {
        closes.push(closes[i] * f64::exp(random(-0.03, 0.03)));
    }
    let scale = 100.0 / closes[700];
    let closes: Vec<f64> = closes.iter().map(|c| c * scale).collect();
    let (mut checked, mut blocked) = (0, 0);
    while checked < 300 {
        let width = random(1.0, 6.0).round();
        let (put, call) = (random(88.0, 100.0).round(), random(100.0, 112.0).round());
        let near = random(0.8, 5.0);
        let far = near * random(0.3, 0.95);
        let legs = match random(0.0, 4.0) as u32 {
            0 => json!([leg("buy", "call", call, near, 1)]),
            1 => json!([leg("sell", "put", put, near, 1), leg("buy", "put", put - width, far, 1)]),
            2 => json!([leg("buy", "call", call, near, 1), leg("sell", "call", call + width, far, 1)]),
            _ => json!([
                leg("buy", "put", put - width, far, 1),
                leg("sell", "put", put, near, 1),
                leg("sell", "call", call, near, 1),
                leg("buy", "call", call + width, far, 1)
            ]),
        };
        let t = trade("SPY", 100.0, "close", legs);
        let Ok(r) = estimate(t, &closes, json!({"exitCost": random(0.0, 40.0)})) else { continue };
        checked += 1;
        blocked += usize::from(r.exit_may_not_fill > 0.0);
        let h = &r.history;
        for score in [
            r.implied_by_options,
            h.with_past_rise,
            h.without_past_rise,
            h.without_luckiest_moves,
            h.older_half,
            h.newer_half,
        ] {
            assert!(score.average >= -r.max_loss - 1e-6, "{score:?} against {}", r.max_loss);
        }
        assert!(r.usual_loss.is_none_or(|l| l <= r.max_loss + 1e-6));
        assert!((0.0..=1.0).contains(&r.exit_may_not_fill));
    }
    assert!(blocked > 50, "the limit must matter in this test: {blocked}");
}

#[test]
fn a_planned_spread_reserves_commission_on_every_leg() {
    // $0.25 against $0.10 might fill as $0.26 against $0.11, which is the same $0.15 but pays commission twice.
    let nine = |bought: f64, sold: f64| {
        same(&trade(
            "XSP",
            682.0,
            "cash",
            json!([leg("buy", "call", 710.0, bought, 9), leg("sell", "call", 714.0, sold, 9)]),
        ))
    };
    let (planned, filled) = (nine(0.25, 0.10), nine(0.26, 0.11));
    let fees = 2.0 * 9.0 * (0.45 + 0.20 + 0.2175);
    for r in [&planned, &filled] {
        assert!((r.max_loss - (135.0 + fees + 0.02)).abs() < 0.02, "{}", r.max_loss);
        assert!(!r.limits.fits_per_trade_limit);
    }
    // A single option fills at the price on the order, so nothing is unknown.
    let one = same(&trade("XSP", 682.0, "cash", json!([leg("buy", "call", 760.0, 0.05, 1)])));
    assert!((one.max_loss - (5.0 + 1.2075)).abs() < 1e-6);
}

#[test]
fn fees_in_the_maximum_loss_are_shown() {
    let r = same(&trade(
        "IWM",
        267.21,
        "close",
        json!([leg("sell", "put", 265.0, 2.32, 1), leg("buy", "put", 263.0, 1.69, 1)]),
    ));
    assert!((r.max_loss - (200.0 - 63.0 + r.fees.in_max_loss)).abs() < 1e-9);
    assert!(r.fees.in_max_loss > r.fees.total);
}

#[test]
fn price_history_files_must_be_real_daily_closes() {
    let read = |text: &str| read_closes(text);
    let no = |text: &str, why: &str| {
        let e = read(text).expect_err(why);
        assert!(e.exit_code() == 2 && e.to_string().contains(why), "wanted {why:?}, got {e}");
    };
    let good = "date,close\n2026-12-23,1\n2026-12-24,2\n2026-12-28,3\n";
    let closes = read(good).expect("reads");
    assert_eq!((closes.prices, closes.end.as_deref()), (vec![1.0, 2.0, 3.0], Some("2026-12-28")));
    assert_eq!(read("1\n2\n").expect("reads").end, None);
    assert_eq!(read(&good.replace("12-28,", "12-28 16:00,")).expect("time is fine").end.as_deref(), Some("2026-12-28"));
    no(&format!("{good}287.21\n"), "line 5 must have a date like the other lines");
    no("1\n2026-12-24,2\n", "line 2 must have a date like the other lines");
    no(&good.replace("12-28", "12-27"), "market was closed"); // a Sunday
    no(&good.replace("12-24", "12-25"), "market was closed"); // Christmas
    no("2026-12-14,1\n2026-12-22,2\n", "gap of over a week");
    assert!(
        read("2001-09-10,1\n2001-09-17,2\n").is_err(),
        "four of five days missing is not a daily history on its own"
    );
    // Juneteenth was an ordinary trading day until 2022.
    assert!(read("2019-06-18,1\n2019-06-19,2\n2019-06-20,3\n").is_ok());
    no("2023-06-16,1\n2023-06-19,2\n", "market was closed");

    // Every weekday of 2025 and 2026, holidays apart, then with some rows missing.
    let mut rows = Vec::new();
    let mut weekday = 2; // 1 January 2025 was a Wednesday
    let holidays = [
        "2025-01-01",
        "2025-01-09",
        "2025-01-20",
        "2025-02-17",
        "2025-04-18",
        "2025-05-26",
        "2025-06-19",
        "2025-07-04",
        "2025-09-01",
        "2025-11-27",
        "2025-12-25",
        "2026-01-01",
        "2026-01-19",
        "2026-02-16",
        "2026-04-03",
        "2026-05-25",
        "2026-06-19",
        "2026-07-03",
        "2026-09-07",
        "2026-11-26",
        "2026-12-25",
    ];
    for year in [2025, 2026] {
        for (month, days) in [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31].into_iter().enumerate() {
            for day in 1..=days {
                let date = format!("{year}-{:02}-{day:02}", month + 1);
                if weekday < 5 && !holidays.contains(&date.as_str()) {
                    rows.push(format!("{date},100\n"));
                }
                weekday = (weekday + 1) % 7;
            }
        }
    }
    // 9 January 2025 was a one-off closure, for President Carter's funeral, so a complete file still reads.
    assert_eq!(read(&rows.concat()).expect("complete").prices.len(), rows.len());
    let without = |skip: &dyn Fn(usize) -> bool| -> String {
        rows.iter().enumerate().filter(|(i, _)| !skip(*i)).map(|(_, r)| r.as_str()).collect()
    };
    assert!(read(&without(&|i| i == 100 || i == 200)).is_ok(), "two missing days in two years is tolerable");
    no(&without(&|i| i > 0 && i % 60 == 0), "trading days are missing");
    no(&without(&|i| i % 5 != 0), "gap of over a week");
    no(&without(&|i| i % 2 != 0), "trading days are missing");
}

#[test]
fn a_freak_rise_gives_no_estimate_instead_of_a_false_one() {
    // A calm stretch, then the price doubles overnight: resized to today's volatility, one day becomes a 743-fold rise.
    let closes: Vec<f64> = (0..500)
        .map(|i| {
            let size = if (40..=60).contains(&i) { 0.00105 } else { 0.01 };
            (if i <= 60 { 50.0 } else { 100.0 }) * f64::exp(f64::from(i % 2 - 1) * size)
        })
        .collect();
    let put = trade("SPY", 100.0, "close", json!([leg("buy", "put", 98.0, 1.2, 1)]));
    let one_night = json!({"iv": 0.5, "days": 2, "sessions": 2});
    let e = estimate(put.clone(), &closes, one_night.clone()).expect_err("one event decides");
    assert!(e.to_string().contains("freak rises") && e.to_string().contains("no estimate"), "{e}");
    // The same prices without the jump give an ordinary answer.
    let r = estimate(put, &steady(500, 100.0), one_night).expect("odds");
    assert!(r.history.without_luckiest_moves.average < 0.0);
    // A 12% day, large but real, is kept.
    let mut real = steady(1000, 100.0);
    for c in real.iter_mut().take(500) {
        *c /= 1.12;
    }
    let call = trade("SPY", 100.0, "close", json!([leg("buy", "call", 103.0, 1.2, 1)]));
    assert!(estimate(call, &real, json!({"iv": 0.3})).is_ok());
}

#[test]
fn an_unadjusted_split_in_a_short_history_is_trimmed_as_one_event() {
    // The same fall sits in all 20 windows that contain it, more than 2% of a short history.
    let mut closes = steady(500, 100.0);
    for c in closes.iter_mut().take(250) {
        *c *= 2.0;
    }
    let put = trade("SPY", 100.0, "close", json!([leg("buy", "put", 95.0, 0.5, 1)]));
    let h = estimate(put, &closes, json!({})).expect("odds").history;
    assert!(h.without_past_rise.average > 0.0 && h.without_luckiest_moves.average < 0.0, "{h:?}");
}

#[test]
fn legs_quoted_at_different_moments_are_not_combined() {
    let ok = |a: &str, b: &str| {
        let row = |time: &str, strike: u32, ask: f64| {
            format!("2026-12-29 {time},2027-01-08,put,{strike},{:.2},{ask:.2},0.19\n", ask - 0.02)
        };
        let rows = format!("{}{}", row(a, 99, 1.0), row(b, 98, 0.7));
        scan_rows(&rows, Some("2026-12-28"), json!({})).expect("scans")
    };
    let together = ok("10:24:00", "10:25:00");
    assert_eq!((together.quotes_used, together.combinations), (2, 4));
    assert!(!together.notes.iter().any(|n| n.contains("minute apart")));
    let apart = ok("10:23:59", "10:25:00");
    assert_eq!((apart.quotes_used, apart.combinations), (2, 2), "only the single options");
    assert!(apart.notes.iter().any(|n| n.contains("Skipped 2 combinations")));
}

#[test]
fn a_bought_option_cannot_cost_less_than_exercising_it() {
    let call = |ticker: &str, settle: &str, ask: f64| {
        run(&trade(ticker, 267.21, settle, json!([leg("buy", "call", 250.0, ask, 1)])))
    };
    let e = call("IWM", "close", 0.82).expect_err("worth $17.21 at once");
    assert!(e.exit_code() == 4 && e.to_string().contains("exercising it at once"), "{e}");
    assert_eq!(call("IWM", "close", 17.20).expect_err("a cent short").exit_code(), 4);
    assert!(call("IWM", "close", 17.21).is_ok());
    // European options cannot be exercised early, however the trade ends.
    let put = |settle| run(&trade("XSP", 682.0, settle, json!([leg("buy", "put", 762.0, 78.6, 1)])));
    assert!(put("cash").is_ok());
    // The live price of a whole spread says nothing about one leg.
    let mut t =
        trade("IWM", 267.21, "close", json!([leg("buy", "call", 250.0, 16.0, 1), leg("sell", "call", 252.0, 14.5, 1)]));
    assert_eq!(run(&t).expect_err("checked by leg").exit_code(), 4);
    t["net"] = json!(-1.5);
    assert!(run(&t).is_ok());
}

#[test]
fn one_unusable_row_does_not_stop_the_scan() {
    let ok = |rows: &str| scan_rows(rows, Some("2026-12-28"), json!({}));
    let bad = GOOD.replace(",99,", ",98,").replace("0.19", "5.1");
    let r = ok(&format!("{GOOD}{bad}")).expect("scans");
    assert_eq!((r.quotes_used, r.unusable_quotes_dropped), (1, 1));
    refused(ok(&GOOD.replace("0.19", "19")), 2, "18% is 0.18");
    // Volatility too high for a far expiry leaves the near one alone.
    let far = GOOD.replace("2027-01-08", "2027-12-17").replace("0.19", "2.0");
    let r = ok(&format!("{GOOD}{far}")).expect("scans");
    assert!(
        r.fit_both_limits == 2 && r.best.len() == 1 && r.notes.iter().any(|n| n.contains("No estimate for 1")),
        "{:?}",
        r.notes
    );
    // An empty open interest only matters when a minimum was asked for.
    let chain =
        "quote_time,expiry,type,strike,bid,ask,iv,open_interest\n2026-12-29 10:25,2027-01-08,put,99,0.80,0.82,0.19,\n";
    let closes = Closes { prices: steady(1000, 100.0), end: None };
    let used = |least: u32| {
        let input = json!({"underlying": "IWM", "spot": 100, "asOf": "2026-12-29 10:25", "settle": "close", "account": 5000, "openRisk": 0, "minOpenInterest": least});
        scan(&serde_json::from_value(input).expect("parses"), chain, &closes)
    };
    assert_eq!(used(0).expect("scans").quotes_used, 1);
    refused(used(1), 4, "no usable quotes");
}

#[test]
fn a_scan_ranks_by_average_for_each_dollar_at_risk_and_uses_the_right_volatility() {
    let row = |kind: &str, strike: u32, mid: f64, iv: f64| {
        format!("2026-12-29 10:25,2027-01-08,{kind},{strike},{:.2},{:.2},{iv}\n", mid - 0.01, mid + 0.01)
    };
    let rows = [
        row("put", 97, 0.35, 0.30),
        row("put", 98, 0.60, 0.26),
        row("put", 99, 0.95, 0.22),
        row("call", 101, 0.90, 0.19),
        row("call", 102, 0.55, 0.18),
        row("call", 104, 0.20, 0.17),
    ];
    let r = scan_rows(&rows.concat(), Some("2026-12-28"), json!({"top": 500, "spot": 99.9})).expect("scans");
    assert_eq!(r.expiries[0].implied_volatility, 0.22, "99 is the strike nearest 99.9");
    assert!(r.best.len() > 15);
    let worth: Vec<f64> = r.best.iter().map(|c| c.without_luckiest_moves.average / c.max_loss).collect();
    assert!(worth.windows(2).all(|w| w[0] >= w[1]), "{worth:?}");
    let plain: Vec<f64> = r.best.iter().map(|c| c.without_luckiest_moves.average).collect();
    assert!(plain.windows(2).any(|w| w[0] < w[1]), "otherwise this does not test the division");

    let spread = r.best.iter().find(|c| c.legs == "buy 98 put at 0.61, sell 99 put at 0.94").expect("listed");
    let t = trade("IWM", 99.9, "close", json!([leg("buy", "put", 98.0, 0.61, 1), leg("sell", "put", 99.0, 0.94, 1)]));
    let same_day = |iv: f64| {
        let o = estimate(t.clone(), &steady(1000, 100.0), json!({"iv": iv, "days": 10, "sessions": 7, "exitCost": 2}));
        o.expect("odds").implied_by_options.average
    };
    assert!((same_day(0.22) - spread.implied_by_options.average).abs() < 1e-6, "the sold strike's volatility");
    assert!((same_day(0.26) - spread.implied_by_options.average).abs() > 0.1);
}

#[test]
fn extra_slippage_lowers_every_result_by_that_amount() {
    let mut t =
        trade("SPY", 100.0, "close", json!([leg("sell", "put", 99.0, 1.5, 1), leg("buy", "put", 97.0, 0.9, 1)]));
    let closes = steady(1000, 100.0);
    let before = estimate(t.clone(), &closes, json!({})).expect("odds");
    t["slip"] = json!(5);
    let after = estimate(t, &closes, json!({})).expect("odds");
    assert!((before.implied_by_options.average - after.implied_by_options.average - 5.0).abs() < 1e-9);
    assert!((after.max_loss - before.max_loss - 5.0).abs() < 1e-9);
}

#[test]
fn a_bad_diagonal_states_its_real_loss_for_every_contract() {
    let mut legs = json!([leg("sell", "call", 20.0, 0.75, 2), leg("buy", "call", 22.0, 0.95, 2)]);
    legs[0]["expiry"] = json!("2027-01-29");
    legs[1]["expiry"] = json!("2027-02-26");
    let mut t = trade("F", 20.0, "close", legs);
    t["slip"] = json!(10);
    // $400 between the strikes, $40 paid, four orders of two contracts at $1.825, two sale charges, $10 of slippage.
    let loss = 400.0 + 40.0 + 4.0 * 1.825 + 0.01 + 2.0 * 6.0 * 0.00206 + 10.0;
    let e = run(&t).expect_err("not capped at the debit");
    assert!(e.exit_code() == 3 && e.to_string().contains(&format!("about ${loss:.2}")), "{loss} {e}");
}

#[test]
fn a_long_plan_needs_enough_history_after_removing_one_whole_event() {
    // 200 sessions: one event can fill 200 windows, and 250 more must be left. 200 + 200 + 250 + 20 closes.
    let put = trade("XSP", 100.0, "cash", json!([leg("sell", "put", 90.0, 3.0, 1), leg("buy", "put", 88.0, 2.4, 1)]));
    let plan = json!({"iv": 0.21, "days": 290, "sessions": 200});
    let e = estimate(put.clone(), &steady(668, 100.0), plan.clone()).expect_err("669 closes");
    assert!(e.to_string().contains("needs at least 670"), "{e}");
    let r = estimate(put, &steady(669, 100.0), plan).expect("670 closes");
    assert_eq!((r.windows, r.separate_windows), (450, 2));
}

#[test]
fn an_exit_that_fails_half_the_time_costs_the_whole_maximum_loss_each_time() {
    // Days alternate +3% and -1%. Without the average rise of about 1%, that is up 2% or down 2%.
    let mut closes = vec![100.0];
    for i in 0..400 {
        closes.push(closes[i] * f64::exp(if i % 2 == 0 { 0.03 } else { -0.01 }));
    }
    let closes: Vec<f64> = closes.iter().map(|c| c * 100.0 / closes[400]).collect();
    let put = trade("SPY", 100.0, "close", json!([leg("buy", "put", 99.0, 0.5, 1)]));
    let r = estimate(put, &closes, json!({"days": 2, "sessions": 2, "exitCost": 20})).expect("odds");
    assert_eq!(r.exit_may_not_fill, 0.5, "after a rise the put is worth less than the $20 it costs to sell");
    let h = r.history;
    assert_eq!(h.without_past_rise.win_rate, 0.5);
    assert!((r.usual_loss.expect("losses") - r.max_loss).abs() < 1e-9, "every loss is the maximum loss");
    assert!((h.without_past_rise.average - (r.usual_win.expect("wins") - r.max_loss) / 2.0).abs() < 1e-9);
}

#[test]
fn a_single_option_takes_its_price_from_the_leg() {
    let mut t = trade("XSP", 741.9, "cash", json!([leg("buy", "call", 780.0, 0.10, 14)]));
    assert!(same(&t).limits.fits_per_trade_limit);
    t["net"] = json!(-0.10);
    let e = run(&t).expect_err("nothing to split between legs");
    assert!(e.exit_code() == 2 && e.to_string().contains("whole spread"), "{e}");
}

#[test]
fn fractions_of_a_second_count() {
    let row = |time: &str, strike: u32, ask: f64| {
        format!("2026-12-29 {time},2027-01-08,put,{strike},{:.2},{ask:.2},0.19\n", ask - 0.02)
    };
    let ok = |rows: String| scan_rows(&rows, Some("2026-12-28"), json!({})).expect("scans");
    let pair = |a: &str, b: &str| ok(row(a, 99, 1.0) + &row(b, 98, 0.7)).combinations;
    assert_eq!(pair("10:24:00.001", "10:25:00.999"), 2, "60.998 seconds apart");
    assert_eq!(pair("10:24:00.5", "10:25:00.500"), 4, "exactly 60");
    assert_eq!(pair("10:24:00.5", "10:25:00.500001"), 2);
    // Two updates within one second: the later one wins.
    let r = ok(row("10:25:07.200", 99, 1.0) + &row("10:25:07.9", 99, 1.1));
    assert!(r.conflicting_quotes_dropped.is_empty() && r.stale_quotes_dropped.len() == 1);
    assert!(r.best[0].legs.contains("at 1.10"), "{}", r.best[0].legs);
    let at = |as_of: &str| scan_rows(&row("10:25:07.5", 99, 1.0), Some("2026-12-28"), json!({"asOf": as_of}));
    assert!(at("2026-12-29 10:25").is_ok() && at("2026-12-29 10:25:07").is_ok() && at("2026-12-29 10:25:07.5").is_ok());
    refused(at("2026-12-29 10:25:07.4"), 4, "later than asOf");
    refused(at("2026-12-29 10:25:06"), 4, "later than asOf");
}

#[test]
fn a_contract_without_a_quote_time_is_set_aside() {
    let ok = |rows: &str| scan_rows(rows, Some("2026-12-28"), json!({}));
    let no_market = ",2027-01-08,call,120,0,0,\n";
    let r = ok(&format!("{GOOD}{no_market}")).expect("scans");
    assert_eq!((r.quotes_used, r.unusable_quotes_dropped), (1, 1));
    // The same contract with an older time must not come back to life.
    let untimed = GOOD.replace("2026-12-29 10:25", "");
    let other = GOOD.replace(",99,", ",98,");
    for rows in [format!("{GOOD}{untimed}{other}"), format!("{untimed}{GOOD}{other}")] {
        let r = ok(&rows).expect("scans");
        assert_eq!((r.quotes_used, r.unusable_quotes_dropped), (1, 1));
        assert!(r.best.iter().all(|c| !c.legs.contains(" 99 ")));
    }
    refused(ok(&untimed), 4, "no usable quotes");
}

#[test]
fn a_date_without_a_time_is_noted_and_open_interest_is_a_minimum() {
    let noted = |as_of: &str| {
        let r = scan_rows(GOOD, Some("2026-12-28"), json!({"asOf": as_of})).expect("scans");
        r.notes.iter().any(|n| n.contains("asOf has no time"))
    };
    assert!(noted("2026-12-29") && !noted("2026-12-29 10:25"));
    let chain = "expiry,type,strike,bid,ask,iv,open_interest\n2027-01-08,put,99,0.80,0.82,0.19,5\n";
    let closes = Closes { prices: steady(1000, 100.0), end: None };
    let used = |least: u32| {
        let input = json!({"underlying": "IWM", "spot": 100, "asOf": "2026-12-29", "settle": "close", "account": 5000, "openRisk": 0, "minOpenInterest": least});
        scan(&serde_json::from_value(input).expect("parses"), chain, &closes)
    };
    let r = used(5).expect("scans");
    assert!(r.quotes_used == 1 && !r.notes.iter().any(|n| n.contains("asOf has no time")), "no times to compare");
    refused(used(6), 4, "no usable quotes");
}

#[test]
fn dated_estimates_check_their_own_calendar() {
    let put = || {
        let mut t = trade("IWM", 100.0, "close", json!([leg("buy", "put", 98.0, 1.2, 1)]));
        t["expiry"] = json!("2027-01-08");
        t
    };
    let ask = |t: Value, end: &str, days: u32, sessions: u32| {
        let mut input: optcalc::odds::OddsInput = serde_json::from_value(
            json!({"trade": t, "iv": 0.2, "days": days, "sessions": sessions, "closes": steady(1000, 100.0)}),
        )
        .expect("parses");
        input.closes_end = Some(end.into());
        odds(input)
    };
    // 30 and 31 December, then 4 to 8 January.
    assert!(ask(put(), "2026-12-28", 10, 7).is_ok());
    let e = ask(put(), "2026-12-28", 10, 10).expect_err("calendar days given twice");
    assert!(e.to_string().contains("sessions must be 7"), "{e}");
    let mut holiday = put();
    holiday["expiry"] = json!("2027-01-01");
    assert!(ask(holiday, "2026-12-28", 3, 2).expect_err("New Year").to_string().contains("market is closed"));
    // Sunday 27 December, after Thursday's close.
    assert!(ask(put(), "2026-12-24", 12, 9).expect_err("Sunday").to_string().contains("market is closed"));
}

#[test]
fn a_header_is_told_apart_from_a_date_with_a_t() {
    let rows = "2026-12-24T16:00:00,1\n2026-12-28T16:00:00,2\n";
    let want = Closes { prices: vec![1.0, 2.0], end: Some("2026-12-28".into()) };
    assert_eq!(read_closes(rows).expect("no header"), want);
    assert_eq!(read_closes(&format!("time,close\n{rows}")).expect("header"), want);
}

#[test]
fn the_same_option_cannot_be_listed_twice() {
    let pair = [leg("buy", "call", 267.0, 3.40, 1), leg("sell", "call", 270.0, 2.02, 1)];
    let twice = json!([pair[0], pair[1], pair[0], pair[1]]);
    let mut t = trade("IWM", 267.21, "close", twice);
    for net in [Value::Null, json!(-1.38)] {
        t["net"] = net;
        let e = run(&t).expect_err("two spreads, priced as one");
        assert!(e.exit_code() == 2 && e.to_string().contains("leg 3: the 267 option is listed twice"), "{e}");
    }
    let mut grouped =
        trade("IWM", 267.21, "close", json!([leg("buy", "call", 267.0, 3.40, 2), leg("sell", "call", 270.0, 2.02, 2)]));
    grouped["net"] = json!(-1.38);
    let r = same(&grouped);
    assert!(r.max_loss > 276.0 && !r.limits.fits_per_trade_limit, "{}", r.max_loss);
    // Opposite sides of one option cancel out, so that is a mistake too.
    let both = json!([leg("buy", "put", 99.0, 1.0, 1), leg("sell", "put", 99.0, 0.9, 1)]);
    assert_eq!(run(&trade("SPY", 100.0, "close", both)).expect_err("nothing left").exit_code(), 2);
    // Same strike, different type or expiry: different options.
    let straddle = json!([leg("buy", "put", 100.0, 0.5, 1), leg("buy", "call", 100.0, 0.5, 1)]);
    assert!(run(&trade("SPY", 100.0, "close", straddle)).is_ok());
}

#[test]
fn short_holds_also_keep_250_windows() {
    // One session held: 256 windows less 6, the 2% rounded up. 20 + 1 + 256 closes.
    let call = trade("XSP", 100.0, "cash", json!([leg("buy", "call", 101.0, 0.5, 1)]));
    let day = json!({"days": 1, "sessions": 1});
    let e = estimate(call.clone(), &steady(275, 100.0), day.clone()).expect_err("276 closes");
    assert!(e.to_string().contains("needs at least 277"), "{e}");
    assert_eq!(estimate(call.clone(), &steady(276, 100.0), day).expect("277 closes").windows, 256);
    // From six sessions on, one whole holding period is the larger cut: 20 + 6 + 256.
    let e = estimate(call, &steady(280, 100.0), json!({"days": 8, "sessions": 6})).expect_err("281 closes");
    assert!(e.to_string().contains("needs at least 282"), "{e}");
}

#[test]
fn a_time_column_is_never_silently_ignored() {
    let closes = Closes { prices: steady(1000, 100.0), end: Some("2026-12-28".into()) };
    let ok = |name: &str| {
        let input = json!({"underlying": "IWM", "spot": 100, "asOf": "2026-12-29 10:25", "settle": "close", "account": 5000, "openRisk": 0});
        let old = GOOD.replace("12-29", "12-28").replace(",99,", ",98,");
        let chain = format!("{name},expiry,type,strike,bid,ask,iv\n{GOOD}{old}");
        scan(&serde_json::from_value::<ScanInput>(input).expect("parses"), &chain, &closes)
    };
    for name in [
        "quote_time",
        "Quote Time",
        "quote_time_ET",
        "Quote Time (ET)",
        "QUOTE-TIME",
        "\u{feff}quote_time",
        "\"quote_time\"",
    ] {
        let r = ok(name).expect(name);
        assert_eq!((r.quotes_used, r.stale_quotes_dropped.len()), (1, 1), "{name}");
    }
    for name in ["time", "Timestamp", "last_trade_time"] {
        refused(ok(name), 2, "name it quote_time");
    }
}

#[test]
fn volatility_in_percent_is_never_read_as_a_fraction() {
    let closes = |size: f64| -> Vec<f64> { (0..=1000).map(|i| 100.0 * f64::exp(f64::from(i % 2) * size)).collect() };
    let chain = |heading: &str, rows: &[(u32, f64)], prices: Vec<f64>| {
        let input = json!({"underlying": "SHY", "spot": 100, "asOf": "2026-12-29 10:25", "settle": "close", "account": 5000, "openRisk": 0});
        let rows: String =
            rows.iter().map(|(k, iv)| format!("2026-12-29 10:25,2027-01-15,call,{k},0.20,0.25,{iv}\n")).collect();
        let text = format!("quote_time,expiry,type,strike,bid,ask,{heading}\n{rows}");
        scan(&serde_json::from_value::<ScanInput>(input).expect("parses"), &text, &Closes { prices, end: None })
    };
    // Days alternate up and down 0.1%, about 1.6% a year.
    let quiet = || closes(0.001);
    for heading in ["IV (%)", "IV%", "iv %", "iv_pct", "IV Percent"] {
        refused(chain(heading, &[(100, 2.5)], quiet()), 2, "no \"iv\" column");
        refused(chain(heading, &[(100, 2.5), (101, 18.0)], quiet()), 2, "no \"iv\" column");
    }
    // Without a label, 250% on something this quiet still gives it away, alone or beside an 18.
    refused(chain("iv", &[(100, 2.5)], quiet()), 2, "iv must be a fraction");
    refused(chain("iv", &[(100, 2.5), (101, 18.0)], quiet()), 2, "iv must be a fraction");
    assert_eq!(chain("iv", &[(100, 0.025)], quiet()).expect("the right unit").best.len(), 1);
    // 250% is believable when the price really moves that much.
    assert_eq!(chain("iv", &[(100, 2.5)], closes(0.1)).expect("a wild stock").best.len(), 1);
    // The same guard when the number is typed by hand. This history moves about 1.63% a year, so 25 times is 40.7%.
    let typed = |iv: f64| {
        let call = trade("SHY", 100.0, "close", json!([leg("buy", "call", 100.0, 0.25, 1)]));
        estimate(call, &quiet(), json!({"iv": iv}))
    };
    assert!(typed(0.40).is_ok());
    assert!(typed(0.42).expect_err("26 times").to_string().contains("iv must be a fraction"));
}

#[test]
fn failed_exits_are_counted_on_the_right_side() {
    // One day in three jumps 4%, the others slip 0.5% and 2%. Without the average rise: up 3.5%, down 1% and 2.5%.
    let mut closes = vec![100.0];
    for i in 0..600 {
        closes.push(closes[i] * f64::exp([0.04, -0.005, -0.02][i % 3]));
    }
    let closes: Vec<f64> = closes.iter().map(|c| c * 100.0 / closes[600]).collect();
    let put = trade("SPY", 100.0, "close", json!([leg("buy", "put", 99.0, 0.5, 1)]));
    let r = estimate(put, &closes, json!({"days": 2, "sessions": 2, "exitCost": 20})).expect("odds");
    assert!((r.exit_may_not_fill - 1.0 / 3.0).abs() < 0.01, "only the jumps: {}", r.exit_may_not_fill);
}

#[test]
fn good_friday_is_right_in_every_kind_of_year() {
    // Two days before Easter Sunday as given by the ncal command. 2049 and 2076 are the calendar's rare exceptions.
    let fridays = [
        "2017-04-14",
        "2018-03-30",
        "2019-04-19",
        "2020-04-10",
        "2021-04-02",
        "2022-04-15",
        "2023-04-07",
        "2024-03-29",
        "2025-04-18",
        "2026-04-03",
        "2030-04-19",
        "2038-04-23",
        "2049-04-16",
        "2076-04-17",
    ];
    for friday in fridays {
        let day: u32 = friday[8..].parse().expect("day");
        let thursday = format!("{}{:02}", &friday[..8], day - 1);
        assert_eq!(sessions_between(&thursday, friday), Some(0), "{friday}");
    }
}

#[test]
fn a_four_leg_trade_with_sides_quoted_apart_is_counted_as_skipped() {
    let row = |time: &str, kind: &str, strike: u32, ask: f64| {
        format!("2026-12-29 {time},2027-01-08,{kind},{strike},{:.2},{ask:.2},0.19\n", ask - 0.02)
    };
    let ok = |calls: &str| {
        let rows = [
            row("10:24:00", "put", 97, 0.40),
            row("10:24:00", "put", 98, 0.60),
            row(calls, "call", 102, 0.60),
            row(calls, "call", 103, 0.40),
        ];
        scan_rows(&rows.concat(), Some("2026-12-28"), json!({})).expect("scans")
    };
    let (together, apart) = (ok("10:25:00"), ok("10:25:01"));
    assert_eq!((together.combinations, apart.combinations), (9, 8), "four options, four spreads and the condor");
    assert!(apart.notes.iter().any(|n| n.contains("Skipped 1 combinations")), "{:?}", apart.notes);
}

#[test]
fn a_volatility_ranking_is_never_taken_for_volatility() {
    let closes = Closes { prices: steady(1000, 100.0), end: Some("2026-12-28".into()) };
    let ok = |headings: &str, values: &str| {
        let input = json!({"underlying": "IWM", "spot": 100, "asOf": "2026-12-29 10:25", "settle": "close", "account": 5000, "openRisk": 0});
        let chain = format!(
            "quote_time,expiry,type,strike,bid,ask,{headings}\n2026-12-29 10:25,2027-01-08,put,99,0.80,0.82,{values}\n"
        );
        scan(&serde_json::from_value::<ScanInput>(input).expect("parses"), &chain, &closes)
    };
    let average = |r: &Scan| r.best[0].without_luckiest_moves.average;
    let plain = ok("iv", "0.19").expect("scans");
    for other in ["IV Percentile", "IV Rank (%)", "IV Change %", "ivrank", "IV (%)"] {
        // Beside the real figure it is ignored, in either order.
        for (headings, values) in [(format!("{other},iv"), "75,0.19"), (format!("iv,{other}"), "0.19,75")] {
            assert_eq!(average(&ok(&headings, values).expect(other)), average(&plain), "{headings}");
        }
        // Alone it is refused, and the message never says to rename it.
        for headings in [other.to_string(), format!("{other},Implied Volatility")] {
            let e = ok(&headings, if headings.contains(',') { "75,0.19" } else { "75" }).expect_err(other).to_string();
            assert!(e.contains("no \"iv\" column") && e.contains("percentile and change are different"), "{e}");
            assert!(!e.contains("rename") && !e.contains("name it"), "{e}");
        }
    }
    for (headings, values) in
        [("iv,IV", "0.75,0.19"), ("iv,bid", "0.19,0.5"), ("iv,Quote Time (ET)", "0.19,2026-12-28 10:25")]
    {
        refused(ok(headings, values), 2, "more than one");
    }
}
