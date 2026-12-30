//! Expected values are worked out here from contract terms and the published fee schedule, not from the crate.
use optcalc::Error;
use optcalc::calendar::{Closes, sessions_between};
use optcalc::fees::leg_fee;
use optcalc::input::{Side, TradeInput};
use optcalc::odds::{OddsInput, odds};
use optcalc::scan::{Scan, ScanInput, scan};
use optcalc::trade::{Calendar, Entry, Report, SameExpiry, analyse};
use serde_json::{Value, json};

fn seed() -> u64 {
    std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(20_261_230)
}

/// Small seeded generator, so any failure replays with SEED=<n>.
struct Random(u64);
impl Random {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn below(&mut self, n: u32) -> u32 {
        (self.unit() * f64::from(n)) as u32
    }
    fn normal(&mut self) -> f64 {
        (-2.0 * (1.0 - self.unit()).ln()).sqrt() * (2.0 * std::f64::consts::PI * self.unit()).cos()
    }
}

#[track_caller]
fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!((actual - expected).abs() <= tolerance, "{actual} is not {expected} (seed {})", seed());
}

fn leg(side: &str, kind: &str, strike: f64, price: f64) -> Value {
    json!({"side": side, "type": kind, "strike": strike, "price": price})
}

fn with(mut base: Value, extra: Value) -> Value {
    for (k, v) in extra.as_object().expect("object") {
        base[k] = v.clone();
    }
    base
}

fn trade(legs: Value, extra: Value) -> Value {
    with(
        json!({"underlying": "XSP", "spot": 100.0, "expiry": "2027-02-19", "settle": "close", "account": 5000, "openRisk": 0, "legs": legs}),
        extra,
    )
}

fn run(input: Value) -> Result<Report, Error> {
    analyse(TradeInput::from_json(&input.to_string())?)
}

#[track_caller]
fn same(legs: Value, extra: Value) -> SameExpiry {
    match run(trade(legs, extra)) {
        Ok(Report::SameExpiry(r)) => r,
        other => panic!("expected a same-expiry report, got {other:?}"),
    }
}

#[track_caller]
fn refused(input: Value, code: u8, why: &str) {
    let e = run(input).expect_err("should be refused");
    assert!(e.exit_code() == code && e.to_string().contains(why), "expected {code} {why:?}, got {} {e}", e.exit_code());
}

fn spread() -> Value {
    json!([leg("sell", "put", 99.0, 1.0), leg("buy", "put", 98.0, 0.6)])
}

fn move_result(r: &SameExpiry, label: &str) -> f64 {
    r.if_settled_at.iter().find(|m| m.label == label).expect("known move").result
}

#[test]
fn fees_match_the_published_schedule() {
    near(leg_fee(Side::Buy, 1.0, 1), 1.4075, 1e-9);
    near(leg_fee(Side::Sell, 1.0, 1), 1.4175, 1e-9);
    near(leg_fee(Side::Sell, 10.0, 1), 1.4075 + 0.0206, 1e-9);
    near(leg_fee(Side::Buy, 0.10, 1), 1.2075, 1e-9);
    near(leg_fee(Side::Buy, 0.05, 1), 1.2075, 1e-9);
    near(leg_fee(Side::Buy, 1.0, 5), 2.25 + 1.0 + 5.0 * 0.2175, 1e-9);
    near(leg_fee(Side::Sell, 10.0, 5), 2.25 + 1.0 + 5.0 * 0.2175 + 0.103, 1e-9);
    let r = same(spread(), json!({}));
    near(r.fees.total, 5.65, 0.006);
    near(r.fees.open + r.fees.close, r.fees.total, 1e-9);
    near(same(spread(), json!({"settle": "cash"})).fees.total, 2.83, 0.006);
    let condor = json!([
        leg("buy", "put", 95.0, 0.5),
        leg("sell", "put", 96.0, 0.7),
        leg("sell", "call", 104.0, 0.7),
        leg("buy", "call", 105.0, 0.5)
    ]);
    near(same(condor, json!({})).fees.total, 11.30, 0.006);
}

#[test]
fn credit_spread_held_to_settlement_matches_hand_arithmetic() {
    let legs = json!([leg("sell", "put", 100.0, 0.9), leg("buy", "put", 99.0, 0.51)]);
    let r = same(legs, json!({"settle": "cash", "winRate": 0.72}));
    let (win, loss) = (39.0 - 2.825, 61.0 + 2.825);
    near(r.max_win.expect("capped"), win, 1e-6);
    near(r.max_loss, loss, 1e-6);
    near(r.break_even_win_rate.expect("rate"), loss / 100.0, 1e-6);
    near(r.wins_to_recover_one_loss.expect("ratio"), loss / win, 1e-6);
    near(r.average_if_win_or_full_loss.expect("average"), 0.72 * win - 0.28 * loss, 1e-6);
    assert_eq!(r.break_even_prices.len(), 1);
    near(r.break_even_prices[0], 99.63825, 1e-6);
    near(move_result(&r, "crash -40%"), -loss, 1e-6);
    let prices: Vec<f64> = r.if_settled_at.iter().map(|m| m.price.round()).collect();
    assert_eq!(prices, [60.0, 90.0, 95.0, 100.0, 105.0, 110.0, 140.0]);
    near(move_result(&r, "jump +40%"), win, 1e-6);
    near(r.limits.account_after_full_loss, 5000.0 - loss, 1e-6);
    assert!(matches!(r.entry, Entry::Credit(ref d) if (d.0 - 39.0).abs() < 1e-9));
}

#[test]
fn closing_costs_of_a_bad_exit_are_reserved_up_front() {
    // The $0.05 leg might fill above $0.10, so both legs reserve commission. The sale charge is for a 40% fall.
    let r = same(json!([leg("sell", "put", 100.0, 0.30), leg("buy", "put", 98.5, 0.05)]), json!({}));
    near(r.max_loss, 125.0 + 2.825 + 2.815 + 0.000_020_6 * 3850.0, 1e-6);
}

#[test]
fn slippage_adds_to_the_loss_and_reduces_the_win() {
    let (a, b) = (same(spread(), json!({})), same(spread(), json!({"slip": 3.0})));
    near(b.max_loss - a.max_loss, 3.0, 1e-9);
    near(a.max_win.expect("capped") - b.max_win.expect("capped"), 3.0, 1e-9);
}

#[test]
fn limits_follow_the_current_account_and_what_is_already_open() {
    // Risks 145 + 2.825 = 147.83 at settlement.
    let fits = |extra: Value| {
        let legs = json!([leg("sell", "put", 100.0, 1.0), leg("buy", "put", 98.0, 0.45)]);
        let l = same(legs, with(json!({"settle": "cash"}), extra)).limits;
        (l.fits_per_trade_limit, l.fits_total_limit, l.per_trade_limit, l.total_limit)
    };
    assert_eq!(fits(json!({})), (true, true, 150.0, 500.0));
    assert_eq!(fits(json!({"openRisk": 352.0})), (true, true, 150.0, 500.0));
    assert_eq!(fits(json!({"openRisk": 353.0})), (true, false, 150.0, 500.0));
    assert_eq!(fits(json!({"account": 4800.0})), (false, true, 144.0, 480.0));
}

#[test]
fn an_early_profit_target_changes_the_win_used() {
    let r = same(spread(), json!({"settle": "cash", "typicalWin": 20.0, "winRate": 0.72}));
    near(r.wins_to_recover_one_loss.expect("ratio"), r.max_loss / 20.0, 1e-9);
    near(r.average_if_win_or_full_loss.expect("average"), 0.72 * 20.0 - 0.28 * r.max_loss, 1e-9);
    near(r.max_win.expect("capped"), 40.0 - 2.825, 1e-6);
    refused(trade(spread(), json!({"typicalWin": 90.0})), 2, "above the maximum win");
}

#[test]
fn a_live_quote_for_the_whole_spread_replaces_the_leg_prices() {
    assert!(matches!(same(spread(), json!({"net": 0.35})).entry, Entry::Credit(d) if (d.0 - 35.0).abs() < 1e-9));
    let debit = json!([leg("buy", "call", 100.0, 2.0), leg("sell", "call", 102.0, 1.0)]);
    assert!(matches!(same(debit, json!({"net": -1.05})).entry, Entry::Debit(d) if (d.0 - 105.0).abs() < 1e-9));
}

#[test]
fn a_whole_spread_quote_is_for_one_spread() {
    let of = |qty: u32, extra: Value| {
        let n = json!({"qty": qty});
        let legs = json!([with(leg("buy", "call", 100.0, 2.0), n.clone()), with(leg("sell", "call", 102.0, 1.0), n)]);
        same(legs, extra)
    };
    // Two $1 debit spreads cost $200, whether priced by leg or by the quote for one spread.
    near(of(2, json!({"net": -1.0})).max_loss, of(2, json!({})).max_loss, 1e-9);
    assert!(of(2, json!({"net": -1.0})).max_loss > 200.0);
    let fly = json!([
        leg("buy", "put", 48.0, 1.1),
        with(leg("sell", "put", 47.0, 0.8), json!({"qty": 2})),
        leg("buy", "put", 45.0, 0.45)
    ]);
    assert!(
        matches!(same(fly, json!({"spot": 50.0, "net": 0.05})).entry, Entry::Credit(d) if (d.0 - 5.0).abs() < 1e-9)
    );
}

#[test]
fn the_closing_limit_is_the_worst_payoff_of_one_spread() {
    let limit = |legs: Value| same(legs, json!({})).never_pay_more_to_close;
    near(limit(spread()), 1.0, 1e-9);
    let two = |v: Value| with(v, json!({"qty": 2}));
    near(limit(json!([two(leg("sell", "put", 99.0, 1.0)), two(leg("buy", "put", 98.0, 0.6))])), 1.0, 1e-9);
    // A debit spread is never worth less than nothing, so never pay to get out of it.
    near(limit(json!([leg("buy", "call", 100.0, 2.0), leg("sell", "call", 103.0, 0.6)])), 0.0, 1e-9);
    let condor = json!([
        leg("buy", "put", 94.0, 0.4),
        leg("sell", "put", 96.0, 0.9),
        leg("sell", "call", 104.0, 0.9),
        leg("buy", "call", 105.0, 0.5)
    ]);
    near(limit(condor), 2.0, 1e-9);
}

#[test]
fn a_bought_call_has_no_win_cap_and_loses_only_its_cost() {
    let r = same(json!([leg("buy", "call", 100.0, 1.0)]), json!({}));
    assert!(r.win_is_uncapped && r.max_win.is_none() && r.break_even_win_rate.is_none());
    // Closing fees are reserved for a 40% rally: a sale charge of 0.00206 on $40.
    near(r.max_loss, 100.0 + 2.0 * 1.4075 + 0.0824, 0.001);
    assert_eq!(r.break_even_prices.len(), 1);
    near(r.break_even_prices[0], 101.03, 0.01);
    let put = same(json!([leg("buy", "put", 100.0, 1.0)]), json!({}));
    assert!(put.max_win.expect("capped at zero") > 9000.0 && put.break_even_win_rate.is_none());
    // Break-even beyond the 40% jump is still found: 100 a share paid for two calls, plus fees.
    let far = same(json!([with(leg("buy", "call", 150.0, 3.0), json!({"qty": 2}))]), json!({}));
    near(far.break_even_prices[0], 153.0 + (0.99 + 0.4 + 0.435) * 2.0 / 200.0, 0.001);
}

#[test]
fn a_small_butterfly_credit_still_loses_to_fees() {
    let legs = json!([
        leg("buy", "put", 48.0, 1.1),
        with(leg("sell", "put", 47.0, 0.8), json!({"qty": 2})),
        leg("buy", "put", 45.0, 0.45)
    ]);
    let r = same(legs, json!({"spot": 50.0}));
    near(r.fees.total, 9.31, 0.006);
    assert!(move_result(&r, "jump +40%") < 0.0 && r.max_loss > 95.0 + 9.3);
}

#[test]
fn trades_whose_loss_is_not_capped_are_rejected() {
    let two = |v: Value| with(v, json!({"qty": 2}));
    let uncovered = "not covered";
    refused(trade(json!([leg("sell", "call", 105.0, 1.0)]), json!({})), 3, uncovered);
    refused(trade(json!([leg("sell", "put", 95.0, 1.0)]), json!({})), 3, uncovered);
    refused(trade(json!([leg("buy", "put", 99.0, 2.0), two(leg("sell", "put", 98.0, 1.0))]), json!({})), 3, uncovered);
    refused(trade(json!([leg("sell", "call", 105.0, 1.0), leg("buy", "put", 95.0, 1.0)]), json!({})), 3, uncovered);
}

#[test]
fn input_that_could_give_a_confident_wrong_answer_is_refused() {
    let first = |change: Value| {
        trade(json!([with(leg("sell", "put", 99.0, 1.0), change), leg("buy", "put", 98.0, 0.6)]), json!({}))
    };
    refused(first(json!({"quantity": 2})), 2, "unknown field `quantity`");
    refused(first(json!({"underlying": "QQQ"})), 2, "unknown field `underlying`");
    refused(first(json!({"multiplier": 10})), 2, "unknown field `multiplier`");
    refused(first(json!({"price": null})), 2, "just after: ");
    refused(first(json!({"price": 0.0})), 2, "price must be above 0");
    refused(first(json!({"price": 99.0})), 2, "per contract");
    refused(first(json!({"strike": "99"})), 2, "string");
    refused(first(json!({"strike": 0.0})), 2, "strike must be above 0");
    refused(first(json!({"qty": 0})), 2, "qty must be 1 or more");
    refused(first(json!({"qty": 1.5})), 2, "1.5");
    refused(first(json!({"side": "short"})), 2, "short");
    let second = json!([leg("sell", "put", 99.0, 1.0), leg("buy", "put", 98.0, 0.0)]);
    refused(trade(second, json!({})), 2, "leg 2: price");
    let call = json!([leg("buy", "call", 90.0, 100.0)]);
    refused(trade(call, json!({})), 2, "per contract");

    for field in ["account", "openRisk"] {
        let mut missing = trade(spread(), json!({}));
        missing.as_object_mut().expect("object").remove(field);
        refused(missing, 2, &format!("missing field `{field}`"));
    }

    let top = |change: Value| trade(spread(), change);
    for (change, why) in [
        (json!({"spot": 0.0}), "spot must be above 0"),
        (json!({"account": 0.0}), "account must be above 0"),
        (json!({"openRisk": -1.0}), "openRisk must be 0 or more"),
        (json!({"slip": -1.0}), "slip must be 0 or more"),
        (json!({"winRate": 72}), "winRate must be from 0 to 1"),
        (json!({"winRate": -0.1}), "winRate must be from 0 to 1"),
        (json!({"typicalWin": 0.0}), "typicalWin must be dollars above 0"),
        (json!({"settle": null}), "just after: "),
        (json!({"underlying": "SPY", "settle": "cash"}), "only XSP"),
        (json!({"legs": []}), "at least one option"),
        (json!({"underlying": ""}), "one ticker"),
        (json!({"underlying": "SPY,QQQ"}), "one ticker"),
        (json!({"underlying": "spy"}), "one ticker"),
        (json!({"underlying": "TOOLONG"}), "one ticker"),
    ] {
        refused(top(change), 2, why);
    }
    for date in [
        "",
        "2027-2-19",
        "19-02-2027",
        "2027-02-30",
        "2027-13-01",
        "2027-00-10",
        "2027-04-31",
        "2027-02-29",
        "2027-01-00",
        "2027-01-32",
        "2027/02/19",
        "2027-02/19",
        "+027-02-19",
        "20270-2-19",
    ] {
        refused(top(json!({"expiry": date})), 2, "needs an expiry");
    }
    refused(top(json!({"expiry": null})), 2, "needs an expiry");
    for date in ["2028-02-29", "2000-02-29", "2027-12-31", "2027-04-30", "2027-02-28"] {
        assert!(run(top(json!({"expiry": date}))).is_ok(), "{date} is real");
    }
    refused(top(json!({"expiry": "2100-02-29"})), 2, "needs an expiry");
    assert!(run(top(json!({"underlying": "BRK.B"}))).is_ok());
    assert!(run(top(json!({"winRate": 1, "openRisk": 0, "slip": 0}))).is_ok());
}

#[test]
fn impossible_quotes_are_flagged() {
    let never_loses = json!([leg("sell", "put", 99.0, 58.0), leg("buy", "put", 98.0, 40.0)]);
    refused(trade(never_loses, json!({})), 4, "never lose");
    let never_wins = json!([leg("buy", "call", 100.0, 5.0), leg("sell", "call", 102.0, 1.0)]);
    refused(trade(never_wins, json!({})), 4, "never win");
}

fn calendar(kind: &str, sold: f64, bought: f64, extra: Value) -> Result<Report, Error> {
    let legs = json!([
        with(leg("sell", kind, sold, 1.0), json!({"expiry": "2027-01-29"})),
        with(leg("buy", kind, bought, 2.2), json!({"expiry": "2027-02-26"}))
    ]);
    run(trade(legs, with(json!({"underlying": "IWM", "stockOrEtf": true}), extra)))
}

#[test]
fn calendars_are_capped_only_when_the_bought_strike_is_as_good() {
    for (kind, sold, bought) in
        [("call", 100.0, 100.0), ("call", 102.0, 100.0), ("put", 98.0, 100.0), ("put", 100.0, 100.0)]
    {
        let Ok(Report::Calendar(Calendar { entry, max_loss, limits, fees, only_if, .. })) =
            calendar(kind, sold, bought, json!({"slip": 2.0}))
        else {
            panic!("{kind} {sold}/{bought} should be a calendar")
        };
        assert!(matches!(entry, Entry::Debit(d) if (d.0 - 120.0).abs() < 1e-9));
        near(max_loss, 122.0 + fees.total, 1e-9);
        // Sale charge on the bought option after the larger 40% move.
        let worth = if kind == "call" { 140.0 - bought } else { bought - 60.0 };
        near(fees.close, 1.4075 * 2.0 + 0.00206 * worth, 1e-6);
        near(limits.account_after_full_loss, 5000.0 - max_loss, 1e-9);
        assert!(limits.fits_per_trade_limit && only_if.contains("2027-01-29"));
    }
    let rejected = |r: Result<Report, Error>, why: &str| {
        let e = r.expect_err("should be rejected");
        assert!(e.exit_code() == 3 && e.to_string().contains(why), "{e}");
    };
    rejected(calendar("call", 100.0, 102.0, json!({})), "worse than the sold");
    rejected(calendar("put", 100.0, 98.0, json!({})), "worse than the sold");
    for index in ["XSP", "SPX", "RUT", "NDX", "VIX"] {
        rejected(calendar("call", 100.0, 100.0, json!({"underlying": index})), "index options");
    }
    // $20 debit, $2 strike gap: $220 plus fees. Checked against moomoo's own diagonal example.
    let legs = json!([
        with(leg("sell", "call", 20.0, 0.75), json!({"expiry": "2027-01-29"})),
        with(leg("buy", "call", 22.0, 0.95), json!({"expiry": "2027-02-26"}))
    ]);
    rejected(run(trade(legs, json!({"underlying": "F", "spot": 20.0}))), "$225.65 including fees");
    let e = calendar("call", 100.0, 100.0, json!({"winRate": 0.5})).expect_err("no win rate for calendars");
    assert_eq!(e.exit_code(), 2);
    assert_eq!(calendar("call", 100.0, 100.0, json!({"typicalWin": 5.0})).expect_err("no target").exit_code(), 2);
    assert_eq!(calendar("call", 100.0, 100.0, json!({"net": 0.0})).expect_err("costs money").exit_code(), 4);

    let shaped = |a: Value, b: Value| run(trade(json!([a, b]), json!({"underlying": "IWM"})));
    let on = |v: Value, date: &str| with(v, json!({"expiry": date}));
    let (jan, feb) = ("2027-01-29", "2027-02-26");
    rejected(
        shaped(on(leg("sell", "call", 100.0, 2.2), feb), on(leg("buy", "call", 100.0, 1.0), jan)),
        "after the sold",
    );
    rejected(shaped(on(leg("buy", "call", 100.0, 2.2), feb), on(leg("buy", "call", 100.0, 1.0), jan)), "exactly one");
    rejected(shaped(on(leg("sell", "call", 100.0, 2.2), feb), on(leg("sell", "call", 100.0, 1.0), jan)), "exactly one");
    rejected(shaped(on(leg("buy", "put", 100.0, 2.2), feb), on(leg("sell", "call", 100.0, 1.0), jan)), "exactly one");
    let two = with(on(leg("sell", "call", 100.0, 1.0), jan), json!({"qty": 2}));
    rejected(shaped(on(leg("buy", "call", 100.0, 2.2), feb), two), "exactly one");
    let three = json!([
        on(leg("buy", "call", 100.0, 2.2), feb),
        on(leg("sell", "call", 101.0, 1.0), jan),
        leg("buy", "call", 102.0, 0.5)
    ]);
    rejected(run(trade(three, json!({"underlying": "IWM"}))), "exactly one");
}

#[test]
fn no_price_beats_the_stated_extremes_on_random_trades() {
    let mut rnd = Random(seed());
    let (mut usable, mut reached_loss) = (0, 0);
    for case in 0..6000 {
        let mut legs = Vec::new();
        for _ in 0..1 + rnd.below(3) {
            let kind = if rnd.unit() < 0.5 { "put" } else { "call" };
            let strike = |r: &mut Random| 80.0 + f64::from(r.below(40));
            legs.push(leg("buy", kind, strike(&mut rnd), 0.01 + rnd.unit() * 5.0));
            if rnd.unit() < 0.8 {
                legs.push(leg("sell", kind, strike(&mut rnd), 0.01 + rnd.unit() * 5.0));
            }
        }
        let held = rnd.unit() < 0.5;
        let repeated = legs
            .iter()
            .enumerate()
            .any(|(i, a)| legs[..i].iter().any(|b| a["strike"] == b["strike"] && a["type"] == b["type"]));
        let r = match run(trade(json!(legs), json!({"settle": if held { "cash" } else { "close" }}))) {
            Err(Error::Input(m)) if repeated && m.contains("listed twice") => continue,
            other if repeated => panic!("a repeated option got through: {other:?}"),
            Ok(Report::SameExpiry(r)) => r,
            Err(Error::Quotes(_)) => continue,
            Err(Error::Unsafe(m)) if !held && m.contains("always worth") => continue,
            other => panic!("seed {} case {case}: {other:?}", seed()),
        };
        usable += 1;
        let result = |s: f64| -> f64 {
            legs.iter()
                .map(|l| {
                    let (k, p) = (l["strike"].as_f64().expect("strike"), l["price"].as_f64().expect("price"));
                    let worth = if l["type"] == "call" { s - k } else { k - s }.max(0.0);
                    let bought = l["side"] == "buy";
                    let sale = |per_share: f64| (per_share * 0.00206).max(0.01);
                    let open =
                        1.2075 + if p > 0.1 || legs.len() > 1 { 0.2 } else { 0.0 } + if bought { 0.0 } else { sale(p) };
                    let close = if held { 0.0 } else { 1.4075 + if bought { sale(worth) } else { 0.0 } };
                    (if bought { 100.0 } else { -100.0 }) * (worth - p) - open - close
                })
                .sum()
        };
        let mut worst = f64::INFINITY;
        for step in 0..=80 {
            let v = result(60.0 + f64::from(step));
            worst = worst.min(v);
            assert!(v >= -r.max_loss - 1e-6, "loss exceeded: seed {} case {case}", seed());
            assert!(r.max_win.is_none_or(|w| v <= w + 0.05), "win exceeded: seed {} case {case}", seed());
        }
        // Fees are reserved for the worse of the two extremes, which can add a sale charge on each bought leg.
        if (worst + r.max_loss).abs() < if held { 0.05 } else { 0.5 } {
            reached_loss += 1;
        }
    }
    assert!(usable > 3000, "only {usable} usable");
    // Every strike lies on the grid, so the stated loss is not just safe but close to exact.
    assert_eq!(reached_loss, usable, "the stated loss is overstated");
}

fn market(rnd: &mut Random, days: usize, volatility: f64, drift: f64) -> Vec<f64> {
    let mut c = vec![100.0];
    for i in 0..days {
        c.push(c[i] * (drift + volatility / 252f64.sqrt() * rnd.normal()).exp());
    }
    let last = c[days];
    c.iter().map(|x| x * 100.0 / last).collect()
}

fn odds_input(extra: Value) -> Result<OddsInput, serde_json::Error> {
    let legs = json!([leg("sell", "put", 100.0, 2.0), leg("buy", "put", 98.0, 1.1)]);
    let base = json!({"trade": trade(legs, json!({"settle": "cash"})), "iv": 0.2, "days": 30, "sessions": 21});
    serde_json::from_value(with(base, extra))
}

#[test]
fn odds_match_a_made_up_market_with_known_answers() {
    let mut rnd = Random(seed());
    let closes = market(&mut rnd, 30_000, 0.2, 0.001);
    let r = odds(odds_input(json!({"closes": closes.clone()})).expect("valid")).expect("odds");
    // Break-even price is 99.128. With 20% volatility over 30 days and no rise, P(above) = N(0.1241) = 0.549.
    near(r.implied_by_options.win_rate, 0.549, 0.002);
    // Black-Scholes, no interest: 100/98 put spread worth 2.2872 - 1.4033 = 0.8838, so 90 - 88.38 - 2.83 in fees.
    near(r.implied_by_options.average, -1.2052, 0.001);
    assert!(r.history.with_past_rise.win_rate > r.history.without_past_rise.win_rate + 0.1, "a rising past flatters");
    near(r.history.without_past_rise.win_rate, 0.55, 0.06);
    let halves = (r.history.older_half.average + r.history.newer_half.average) / 2.0;
    near(halves, r.history.without_past_rise.average, 0.01);
    assert!(r.history.older_half.average != r.history.newer_half.average);
    // Past moves are resized to today's volatility.
    near(r.typical_move / (r.recent_volatility * (21.0f64 / 252.0).sqrt()), 1.05, 0.15);
    assert_eq!((r.windows, r.separate_windows), (30_001 - 20 - 21, (30_001 - 20 - 21) / 21));
    near(r.max_loss, 110.0 + 2.825, 1e-6);
    near(r.implied_volatility, 0.2, 1e-12);
    assert!(r.note.starts_with("Estimates for holding"));
    let early = trade(
        json!([leg("sell", "put", 100.0, 2.0), leg("buy", "put", 98.0, 1.1)]),
        json!({"settle": "cash", "typicalWin": 40.0}),
    );
    let r = odds(odds_input(json!({"closes": closes, "trade": early})).expect("valid")).expect("odds");
    assert!(r.note.contains("does NOT match") || r.note.contains("Does NOT match"));
}

#[test]
fn a_profit_that_rests_on_one_crash_is_exposed() {
    // Calm for years except one 30% crash. A far put looks good on average, only because of that crash.
    let mut closes = vec![100.0];
    for i in 0..3000 {
        let step = if i == 1500 { -0.35 } else { [0.01, -0.01][i % 2] };
        closes.push(closes[i] * f64::exp(step));
    }
    let closes: Vec<f64> = closes.iter().map(|c| c * 100.0 / closes[3000]).collect();
    let put = trade(json!([leg("buy", "put", 88.0, 0.05)]), json!({}));
    let r = odds(odds_input(json!({"trade": put, "closes": closes})).expect("parses")).expect("odds");
    assert!(r.history.without_past_rise.average > 0.0, "{:?}", r.history);
    assert!(r.history.without_luckiest_moves.average < 0.0, "{:?}", r.history);
}

#[test]
fn the_win_rate_needed_matches_the_average_win_and_loss() {
    let closes = market(&mut Random(seed()), 3000, 0.2, 0.0);
    let r = odds(odds_input(json!({"closes": closes})).expect("parses")).expect("odds");
    let (rate, score) = (r.win_rate_needed.expect("some wins"), r.history.without_past_rise);
    let (usual_win, usual_loss) = (r.usual_win.expect("wins"), r.usual_loss.expect("losses"));
    near(score.win_rate * usual_win - (1.0 - score.win_rate) * usual_loss, score.average, 1e-6);
    near(rate * usual_win - (1.0 - rate) * usual_loss, 0.0, 1e-6);
    assert!(usual_win > 0.0 && usual_loss > 0.0 && usual_loss <= r.max_loss);
    // Dropping the best 2% can only lower the average, and by no more than 2% of the full range.
    let drop = score.average - r.history.without_luckiest_moves.average;
    assert!(drop > 0.0 && drop < 0.03 * 200.0, "{drop}");
}

#[test]
fn recent_volatility_is_the_sample_deviation_of_the_last_twenty_days() {
    // Daily moves alternate +3% and -1%: average 1%, each 2% away from it, so 0.02 * sqrt(20 / 19).
    let mut closes = vec![100.0];
    for i in 0..400 {
        closes.push(closes[i] * f64::exp(if i % 2 == 0 { 0.03 } else { -0.01 }));
    }
    let closes: Vec<f64> = closes.iter().map(|c| c * 100.0 / closes[400]).collect();
    let r = odds(odds_input(json!({"closes": closes})).expect("parses")).expect("odds");
    near(r.recent_volatility, 0.02 * (20.0f64 / 19.0).sqrt() * 252f64.sqrt(), 1e-9);
}

#[test]
fn odds_refuse_input_that_would_mislead() {
    let mut rnd = Random(seed());
    let closes = market(&mut rnd, 400, 0.2, 0.0);
    let refuse = |extra: Value, why: &str| {
        let e = odds(odds_input(with(json!({"closes": closes}), extra)).expect("parses")).expect_err("refused");
        assert!(e.exit_code() == 2 && e.to_string().contains(why), "{e}");
    };
    refuse(json!({"iv": 20}), "fraction");
    refuse(json!({"iv": 0}), "fraction");
    refuse(json!({"days": 0, "sessions": 1}), "above 0");
    refuse(json!({"sessions": 0}), "above 0");
    refuse(json!({"sessions": 31}), "cannot exceed calendar days");
    refuse(json!({"closes": closes[..311].to_vec()}), "needs at least 312");
    refuse(json!({"closes": vec![0.0; 400]}), "above 0");
    refuse(json!({"closes": vec![100.0; 400]}), "barely move");
    assert!(
        odds(odds_input(json!({"closes": closes[closes.len() - 312..].to_vec()})).expect("parses")).is_ok(),
        "312 is enough"
    );
    assert!(
        odds(odds_input(json!({"closes": closes, "days": 21})).expect("parses")).is_ok(),
        "days may equal sessions"
    );

    let spy = |scale: f64| {
        let input =
            odds_input(json!({"closes": closes.iter().map(|c| c * scale).collect::<Vec<_>>()})).expect("parses");
        let mut input = OddsInput { ..input };
        input.trade.underlying = "SPY".into();
        input.trade.settle = optcalc::input::Settle::Close;
        odds(input)
    };
    assert!(spy(1.0).is_ok() && spy(1.09).is_ok());
    assert!(spy(1.11).is_err() && spy(0.89).is_err() && spy(10.0).is_err());
    assert!(
        odds(odds_input(json!({"closes": closes.iter().map(|c| c * 10.0).collect::<Vec<_>>()})).expect("parses"))
            .is_ok()
    );

    let dates = json!([
        with(leg("sell", "call", 100.0, 1.0), json!({"expiry": "2027-01-29"})),
        with(leg("buy", "call", 100.0, 2.2), json!({"expiry": "2027-02-26"}))
    ]);
    refuse(json!({"trade": trade(dates, json!({"underlying": "IWM", "stockOrEtf": true}))}), "calendars");
    assert!(odds_input(json!({"close": []})).is_err(), "a misspelt field is refused");
}

/// Put and call prices from Black-Scholes with no interest, using a numeric normal integral.
fn fair(kind: &str, spot: f64, strike: f64, iv: f64, days: f64) -> f64 {
    let cdf = |x: f64| {
        let h = x / 400.0;
        let f = |z: f64| (-z * z / 2.0).exp() / (2.0 * std::f64::consts::PI).sqrt();
        let inner: f64 = (1..400).map(|i| f(f64::from(i) * h) * if i % 2 == 1 { 4.0 } else { 2.0 }).sum();
        0.5 + (f(0.0) + inner + f(x)) * h / 3.0
    };
    let v = iv * (days / 365.0).sqrt();
    let d = (spot / strike).ln() / v + v / 2.0;
    let call = spot * cdf(d) - strike * cdf(d - v);
    if kind == "call" { call } else { call - spot + strike }
}

fn chain(iv: f64, change: impl Fn(&str, i32, f64) -> Option<String>) -> String {
    let mut text = String::from("quote_time,expiry,type,strike,bid,ask,iv\n");
    for kind in ["put", "call"] {
        for strike in 96..=104 {
            let mid = fair(kind, 100.0, f64::from(strike), iv, 30.0);
            let normal =
                format!("2026-12-29 10:25,2027-01-28,{kind},{strike},{:.4},{:.4},{iv}", mid - 0.01, mid + 0.01);
            text += &(change(kind, strike, mid).unwrap_or(normal) + "\n");
        }
    }
    text
}

fn scan_with(chain: &str, closes: &[f64], extra: Value) -> Result<Scan, Error> {
    let base = json!({"underlying": "SPY", "spot": 100.0, "asOf": "2026-12-29", "settle": "close", "account": 5000, "openRisk": 0});
    let input: ScanInput = serde_json::from_value(with(base, extra)).expect("valid scan input");
    scan(&input, chain, &Closes { prices: closes.to_vec(), end: Some("2026-12-28".into()) })
}

#[test]
fn a_scan_finds_the_mispriced_trade_and_ignores_stale_quotes() {
    let closes = market(&mut Random(seed()), 6000, 0.2, 0.0004);
    let recent = {
        let moves: Vec<f64> = closes[closes.len() - 21..].windows(2).map(|c| (c[1] / c[0]).ln()).collect();
        let m = moves.iter().sum::<f64>() / 20.0;
        (moves.iter().map(|x| (x - m).powi(2)).sum::<f64>() / 19.0 * 252.0).sqrt()
    };
    // Fairly priced options lose the costs, so nothing should look clearly good.
    let fair_chain = chain(recent, |_, _, _| None);
    let plain = scan_with(&fair_chain, &closes, json!({})).expect("scans");
    assert_eq!((plain.quotes_used, plain.stale_quotes_dropped.len()), (18, 0));
    // 9 strikes a side: 18 longs, 72 - 12 verticals a side within $5 wide, then the condors.
    assert!(plain.combinations > 18 + 2 * 60);
    assert!(plain.fit_both_limits > 0 && plain.best.len() == 3);
    let worth = |s: &Scan| s.best[0].without_luckiest_moves.average / s.best[0].max_loss;
    assert!(plain.best.iter().all(|c| c.max_loss <= 150.0));

    // The 98 put is bid 0.60 too high. Fresh, it must be sold in the best trade. Stale, it must vanish.
    let rich = |time: &str| {
        let time = time.to_string();
        chain(recent, move |kind, strike, mid| {
            (kind == "put" && strike == 98)
                .then(|| format!("{time},2027-01-28,put,98,{:.4},{:.4},{recent}", mid + 0.59, mid + 0.61))
        })
    };
    let fresh = scan_with(&rich("2026-12-29 10:24"), &closes, json!({})).expect("scans");
    assert!(fresh.best[0].legs.contains("sell 98 put") && worth(&fresh) > worth(&plain) + 0.1);
    assert!(fresh.positive_average > plain.positive_average);
    for old in ["2026-12-29 10:09", "2026-12-28 15:41"] {
        let stale = scan_with(&rich(old), &closes, json!({"top": 50})).expect("scans");
        assert_eq!(stale.stale_quotes_dropped, ["2027-01-28 put 98"]);
        assert!(stale.best.iter().all(|c| !c.legs.contains("98 put")));
    }

    // The figures must equal what the single-trade commands say.
    let best = &fresh.best[0];
    let legs: Vec<Value> = best
        .legs
        .split(", ")
        .map(|l| {
            let w: Vec<&str> = l.split(' ').collect();
            leg(w[0], w[2], w[1].parse().expect("strike"), w[4].parse().expect("price"))
        })
        .collect();
    let again = trade(json!(legs), json!({"underlying": "SPY", "expiry": "2027-01-28"}));
    near(same(json!(legs), json!({"underlying": "SPY"})).max_loss, best.max_loss, 1e-6);
    let input = json!({"trade": again, "iv": recent, "days": 30, "sessions": 20, "closes": closes, "exitCost": best.legs.split(", ").count()});
    let o = odds(serde_json::from_value(input).expect("valid")).expect("odds");
    near(o.history.without_past_rise.average, best.without_past_rise.average, 0.01);
    near(o.implied_by_options.win_rate, best.implied_by_options.win_rate, 1e-6);
    assert_eq!(best.days, 30);
    let e = &fresh.expiries;
    assert_eq!((e.len(), e[0].days, e[0].sessions), (1, 30, 20)); // 22 weekdays, less 1 and 18 January
    near(e[0].implied_volatility, recent, 1e-12);
    near(fresh.recent_volatility.expect("history"), recent, 1e-9);
    let n = closes.len();
    near(fresh.recent_change.expect("history"), closes[n - 1] / closes[n - 21] - 1.0, 1e-9);
}

#[test]
fn trading_days_skip_the_published_market_holidays() {
    // From the New York Stock Exchange calendar. New Year's Day 2028 is a Saturday, so nothing closes for it.
    let closed = [
        "2026-01-01 2026-01-19 2026-02-16 2026-04-03 2026-05-25 2026-06-19 2026-07-03 2026-09-07 2026-11-26 2026-12-25",
        "2027-01-01 2027-01-18 2027-02-15 2027-03-26 2027-05-31 2027-06-18 2027-07-05 2027-09-06 2027-11-25 2027-12-24",
        "2028-01-17 2028-02-21 2028-04-14 2028-05-29 2028-06-19 2028-07-04 2028-09-04 2028-11-23 2028-12-25",
    ]
    .join(" ");
    let mut previous = "2025-12-31".to_string();
    let (mut weekday, mut checked) = (3, 0); // 1 January 2026 was a Thursday
    for year in 2026..=2028 {
        for (m, days) in [31, 28 + i32::from(year == 2028), 31, 30, 31, 30, 31, 31, 30, 31, 30, 31].iter().enumerate() {
            for d in 1..=*days {
                let day = format!("{year}-{:02}-{d:02}", m + 1);
                let open = weekday < 5 && !closed.contains(&day);
                assert_eq!(sessions_between(&previous, &day), Some(usize::from(open)), "{day}");
                (previous, weekday, checked) = (day, (weekday + 1) % 7, checked + 1);
            }
        }
    }
    assert_eq!((checked, sessions_between("2026-12-29", "2027-02-05")), (1096, Some(26)));
}

#[test]
fn a_scan_builds_every_valid_shape_once() {
    let closes = market(&mut Random(seed()), 1000, 0.2, 0.0);
    // Uneven strikes and two expiries, so a mixed-up expiry, width or direction changes the count.
    let strikes = [95.0, 96.0, 98.0, 99.0, 100.0, 101.0, 103.0, 106.0];
    let mut text = String::from("expiry,type,strike,bid,ask,iv\n");
    let mut quotes = Vec::new();
    for (expiry, days) in [("2027-01-15", 17.0), ("2027-01-28", 30.0)] {
        for kind in ["put", "call"] {
            for k in strikes.iter().filter(|k| expiry != "2027-01-15" || **k != 101.0) {
                let mid = fair(kind, 100.0, *k, 0.2, days);
                text += &format!("{expiry},{kind},{k},{:.4},{:.4},0.2\n", mid * 0.99, mid * 1.01);
                quotes.push((expiry, kind, *k));
            }
        }
    }
    for width in [1.0, 2.0, 3.0, 5.0] {
        let mut expected = quotes.len();
        for a in &quotes {
            expected +=
                quotes.iter().filter(|b| b.0 == a.0 && b.1 == a.1 && b.2 != a.2 && (b.2 - a.2).abs() <= width).count();
        }
        for expiry in ["2027-01-15", "2027-01-28"] {
            let k: Vec<f64> = quotes.iter().filter(|q| q.0 == expiry && q.1 == "put").map(|q| q.2).collect();
            for (a, b) in k.iter().flat_map(|a| k.iter().map(move |b| (a, b))) {
                for (c, d) in k.iter().flat_map(|c| k.iter().map(move |d| (c, d))) {
                    expected += usize::from(a < b && b <= c && c < d && b - a == d - c && b - a <= width);
                }
            }
        }
        let r =
            scan_with(&text, &closes, json!({"maxWidth": width, "top": 5000, "account": 1_000_000})).expect("scans");
        assert_eq!(r.combinations, expected, "width {width}");
        assert_eq!(r.best.len(), r.fit_both_limits);
        for c in &r.best {
            let l: Vec<(&str, f64, &str)> = c
                .legs
                .split(", ")
                .map(|l| l.split(' ').collect::<Vec<_>>())
                .map(|w| (w[0], w[1].parse().expect("strike"), w[2]))
                .collect();
            let right = match (c.setup, l.as_slice()) {
                ("long put", [("buy", _, "put")]) | ("long call", [("buy", _, "call")]) => true,
                ("bull put spread", [("buy", a, "put"), ("sell", b, "put")]) => a < b,
                ("bear put spread", [("buy", a, "put"), ("sell", b, "put")]) => a > b,
                ("bull call spread", [("buy", a, "call"), ("sell", b, "call")]) => a < b,
                ("bear call spread", [("buy", a, "call"), ("sell", b, "call")]) => a > b,
                ("iron condor", [("buy", a, "put"), ("sell", b, "put"), ("sell", c, "call"), ("buy", d, "call")]) => {
                    a < b && b < c && c < d
                }
                (
                    "iron butterfly",
                    [("buy", a, "put"), ("sell", b, "put"), ("sell", c, "call"), ("buy", d, "call")],
                ) => a < b && b == c && c < d,
                _ => false,
            };
            assert!(right, "{} {}", c.setup, c.legs);
        }
    }
}

#[test]
fn a_scan_drops_only_the_quotes_it_should() {
    let closes = market(&mut Random(seed()), 1000, 0.2, 0.0);
    let row = |time: &str, strike: i32, bid: f64, ask: f64, interest: u32| {
        format!("{time},2027-01-28,put,{strike},{bid},{ask},0.2,{interest}\n")
    };
    let used = |rows: &[String], extra: Value| {
        let text = format!("quote_time,expiry,type,strike,bid,ask,iv,open_interest\n{}", rows.concat());
        let r = scan_with(&text, &closes, extra).expect("scans");
        (r.quotes_used, r.unusable_quotes_dropped, r.stale_quotes_dropped.len())
    };
    let good = row("2026-12-29 11:05", 100, 2.2, 2.3, 100);
    let with_good = |other: String| [good.clone(), other];
    // Ten minutes apart across the hour is fresh. Sixteen is not.
    assert_eq!(used(&with_good(row("2026-12-29 10:55", 98, 1.3, 1.4, 100)), json!({})), (2, 0, 0));
    assert_eq!(used(&with_good(row("2026-12-29 10:49", 98, 1.3, 1.4, 100)), json!({})), (1, 0, 1));
    // Bid above ask, or a put dearer than its strike, is broken. Bid equal to ask is fine.
    assert_eq!(used(&with_good(row("2026-12-29 11:05", 98, 1.5, 1.4, 100)), json!({})), (1, 1, 0));
    assert_eq!(used(&with_good(row("2026-12-29 11:05", 98, 1.4, 1.4, 100)), json!({})), (2, 0, 0));
    assert_eq!(used(&with_good(row("2026-12-29 11:05", 98, 1.4, 99.0, 100)), json!({})), (1, 1, 0));
    // The interest limit is inclusive, and off unless asked for.
    let thin = with_good(row("2026-12-29 11:05", 98, 1.3, 1.4, 99));
    assert_eq!(used(&thin, json!({"minOpenInterest": 100})), (1, 1, 0));
    assert_eq!(used(&thin, json!({})), (2, 0, 0));
    for wrong in [json!({"maxWidth": 0}), json!({"top": 0})] {
        assert_eq!(scan_with(&chain(0.2, |_, _, _| None), &closes, wrong).expect_err("refused").exit_code(), 2);
    }
}

#[test]
fn a_scan_respects_limits_and_refuses_bad_files() {
    let closes = market(&mut Random(seed()), 1000, 0.2, 0.0);
    let good = chain(0.2, |_, _, _| None);
    let none = scan_with(&good, &closes, json!({"openRisk": 499})).expect("scans");
    assert_eq!((none.fit_both_limits, none.best.len()), (0, 0));
    let narrow = scan_with(&good, &closes, json!({"maxWidth": 1, "top": 500})).expect("scans");
    assert!(narrow.combinations < scan_with(&good, &closes, json!({})).expect("scans").combinations);

    let empty =
        chain(0.2, |_, strike, _| (strike == 100).then(|| "2026-12-29 10:25,2027-01-28,put,100,0,1.2,0.2".into()));
    let r = scan_with(&empty, &closes, json!({})).expect("scans");
    assert_eq!((r.quotes_used, r.unusable_quotes_dropped), (16, 1)); // the same empty quote twice

    let untimed: String = good.lines().map(|l| l.split_once(',').expect("comma").1.to_string() + "\n").collect();
    let r = scan_with(&untimed, &closes, json!({})).expect("scans");
    assert!(r.notes.iter().any(|n| n.contains("no quote_time")));

    for (text, why) in [
        (good.replace("strike", "k"), "no \"strike\" column"),
        (good.replace(",call,", ",cal,"), "bad type"),
        (good.replace("2027-01-28", "28/01/2027"), "bad expiry"),
        (good.replace(",0.2\n", ",20\n"), "iv must be a fraction"),
        (good.replace("2026-12-29 10:25", "10:25am"), "bad quote time"),
        (good.replace(",0.2\n", "\n"), "number of columns"),
        (good.replace("quote_time", "underlying").replace("2026-12-29 10:25", "QQQ"), "bad underlying"),
    ] {
        let e = scan_with(&text, &closes, json!({})).expect_err("refused");
        assert!(e.exit_code() == 2 && e.to_string().contains(why), "{e}");
    }
    assert_eq!(scan_with("expiry,type,strike,bid,ask,iv\n", &closes, json!({})).expect_err("empty").exit_code(), 4);
    assert_eq!(scan_with(&good, &closes[..100], json!({})).expect_err("short history").exit_code(), 2);
    assert_eq!(scan_with(&good, &closes, json!({"asOf": "today"})).expect_err("date").exit_code(), 2);
    assert_eq!(scan_with(&good, &closes, json!({"asOf": "2027-01-28"})).expect_err("old history").exit_code(), 2);
}
