//! The program as an agent uses it: arguments, standard input, exit codes, stdout against stderr.
use optcalc::calendar::sessions_between;
use std::io::Write;
use std::process::{Command, Output, Stdio};

const SPREAD: &str = r#"{"underlying":"XSP","spot":100,"expiry":"2027-02-19","settle":"cash","account":5000,"openRisk":0,"legs":[
  {"side":"sell","type":"put","strike":99,"price":1.00},{"side":"buy","type":"put","strike":98,"price":0.60}]}"#;

fn run(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_optcalc"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("starts");
    // The program may exit without reading its input, so a closed pipe is fine.
    let _ = child.stdin.take().expect("stdin").write_all(input.as_bytes());
    child.wait_with_output().expect("finishes")
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn scratch(name: &str, text: &str) -> String {
    let path = std::env::temp_dir().join(format!("optcalc-{}-{name}", std::process::id()));
    std::fs::write(&path, text).expect("writes");
    path.to_string_lossy().into_owned()
}

/// The six hundred trading days up to 28 December 2026.
fn dates() -> Vec<String> {
    let days =
        (2024..=2026).flat_map(|y| (1..=12).flat_map(move |m| (1..=31).map(move |d| format!("{y}-{m:02}-{d:02}"))));
    let open = |d: &String| {
        let year: i32 = d[..4].parse().expect("year");
        let before = format!("{}{}", year - 1, "-12-31");
        let yesterday = if &d[5..] == "01-01" { before } else { earlier(d) };
        sessions_between(&yesterday, d) == Some(1)
    };
    let all: Vec<String> = days.filter(open).filter(|d| d.as_str() <= "2026-12-28").collect();
    all[all.len() - 600..].to_vec()
}

/// The day before, except on 1 January.
fn earlier(date: &str) -> String {
    let (month, day): (u32, u32) = (date[5..7].parse().expect("month"), date[8..].parse().expect("day"));
    if day > 1 {
        return format!("{}{:02}", &date[..8], day - 1);
    }
    let last = (28..=31).rev().map(|d| format!("{}-{:02}-{d}", &date[..4], month - 1));
    last.into_iter().find(|d| sessions_between(d, d).is_some()).expect("a real day")
}

#[test]
fn a_trade_prints_only_json() {
    let o = run(&["trade", "-"], SPREAD);
    assert_eq!((o.status.code(), stderr(&o).as_str()), (Some(0), ""));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).expect("json");
    assert_eq!(v["maxLoss"], 62.825);
    assert_eq!(v["maxWin"], 37.175);
    assert_eq!(v["breakEvenPrices"][0], 98.6283);
    assert_eq!(v["fitsPerTradeLimit"], true);
    assert_eq!(v["averageIfWinOrFullLoss"], serde_json::Value::Null);
}

#[test]
fn failures_use_stderr_and_their_own_exit_code() {
    let uncovered = SPREAD.replace("\"buy\"", "\"sell\"");
    let impossible = SPREAD.replace("1.00", "50");
    for (args, input, code, why) in [
        (vec!["trade", "-"], "{", 2, "BAD INPUT"),
        (vec!["trade", "-"], uncovered.as_str(), 3, "REJECTED"),
        (vec!["trade", "-"], impossible.as_str(), 4, "CHECK QUOTES"),
        (vec!["trade", "/no/such/file"], "", 2, "cannot read"),
        (vec!["trade"], "", 2, "--help"),
        (vec!["odds", "-", "--close", "x"], "", 2, "--help"),
    ] {
        let o = run(&args, input);
        assert_eq!(o.status.code(), Some(code), "{args:?}: {}", stderr(&o));
        assert!(stderr(&o).contains(why) && o.stdout.is_empty(), "{args:?}: {}", stderr(&o));
    }
}

#[test]
fn help_works_with_and_without_a_flag() {
    for args in [vec![], vec!["--help"], vec!["trade", "-h"]] {
        let o = run(&args, "");
        assert!(o.status.success() && stdout(&o).contains("USAGE") && stdout(&o).contains("EXIT CODES"));
    }
}

#[test]
fn closes_can_come_from_a_list_or_a_json_file() {
    let odds = format!(r#"{{"trade":{SPREAD},"iv":0.2,"days":52,"sessions":35}}"#);
    let prices: Vec<f64> = (0..600).map(|i| 100.0 + f64::from(i * i * 37 % 101) / 10.0).collect();
    let lines = scratch("lines", &prices.iter().map(|p| format!("{p}\n\n")).collect::<String>());
    let array = scratch("array", &format!("\n{prices:?}"));
    let a = run(&["odds", "-", "--closes", &lines], &odds);
    let b = run(&["odds", "-", "--closes", &array], &odds);
    assert!(a.status.success(), "{}", stderr(&a));
    assert_eq!(a.stdout, b.stdout);
    assert!(stdout(&a).contains("\"windows\": 545"));

    let embedded = odds.replacen('{', &format!(r#"{{"closes":{prices:?},"#), 1);
    assert_eq!(run(&["odds", "-"], &embedded).stdout, a.stdout);
    assert!(stderr(&run(&["odds", "-", "--closes", &lines], &embedded)).contains("given twice"));
    let rows: String = prices.iter().zip(dates()).map(|(p, d)| format!("{d},{p}\n")).collect();
    let csv = scratch("csv", &format!("date,Adj Close\n{rows}"));
    let from_csv = stdout(&run(&["odds", "-", "--closes", &csv], &odds));
    assert_eq!(from_csv.replace("\"2026-12-28\"", "null"), stdout(&a), "the same, but it knows the last date");
    assert_ne!(from_csv, stdout(&a));
    let miscounted = odds.replace("\"sessions\":35", "\"sessions\":36");
    let e = run(&["odds", "-", "--closes", &csv], &miscounted);
    assert!(e.status.code() == Some(2) && stderr(&e).contains("sessions must be 35"), "{}", stderr(&e));
    let late = odds.replace("\"days\":52", "\"days\":53");
    assert!(stderr(&run(&["odds", "-", "--closes", &csv], &late)).contains("must stop before"));
    let chain = scratch(
        "chain",
        "expiry,type,strike,bid,ask,iv\n2027-01-29,put,100,2.2,2.3,0.2\n2027-01-29,put,98,1.3,1.4,0.2\n",
    );
    let spot = prices[599];
    let input = format!(
        r#"{{"underlying":"SPY","spot":{spot},"asOf":"2026-12-29","settle":"close","account":5000,"openRisk":0}}"#
    );
    let one = run(&["scan", "-", "--chain", &chain, "--closes", &csv], &input);
    assert!(stdout(&one).contains("\"combinations\": 4"), "{}", stderr(&one));
    assert_eq!(run(&["scan", "-", "--closes", &csv, "--chain", &chain], &input).stdout, one.stdout);
    let future = scratch("future", &format!("date,close\n{rows}2026-12-29,{spot}\n"));
    assert!(stderr(&run(&["scan", "-", "--chain", &chain, "--closes", &future], &input)).contains("must stop before"));
    let backwards = scratch("backwards", "2026-01-02,100\n2026-01-01,100\n");
    assert!(stderr(&run(&["odds", "-", "--closes", &backwards], &odds)).contains("line 2 is out of order"));
    let repeated = scratch("repeated", "2026-01-02,100\n2026-01-02,100\n");
    assert!(stderr(&run(&["odds", "-", "--closes", &repeated], &odds)).contains("line 2 is out of order"));
    let undated = scratch("undated", "2026-02-30,100\n");
    assert!(stderr(&run(&["odds", "-", "--closes", &undated], &odds)).contains("must start with a date"));
    let volume = scratch("volume", &format!("date,volume\n{rows}"));
    assert!(stderr(&run(&["odds", "-", "--closes", &volume], &odds)).contains("last CSV column"));
    let bad = scratch("bad", "100\nNaN\n");
    assert!(stderr(&run(&["odds", "-", "--closes", &bad], &odds)).contains("line 2"));
    assert!(stderr(&run(&["odds", "-"], &odds)).contains("received 0"));
}

#[test]
fn files_may_start_with_an_invisible_marker() {
    let prices: String =
        dates().iter().enumerate().map(|(i, d)| format!("{d},{}\n", 100 + i * i * 37 % 101 / 10)).collect();
    let chain = "quote_time,expiry,type,strike,bid,ask,iv\n2026-12-28 15:41,2027-01-29,put,98,1.3,1.4,0.2\n\
                 2026-12-29 10:25,2027-01-29,put,97,1.1,1.2,0.2\n";
    let spot = prices.trim_end().rsplit(',').next().expect("a price");
    let input = format!(
        r#"{{"underlying":"SPY","spot":{spot},"asOf":"2026-12-29 10:25","settle":"close","account":5000,"openRisk":0}}"#
    );
    let scan = |mark: &str| {
        let chain = scratch(&format!("marked-chain{}", mark.len()), &format!("{mark}{chain}"));
        let closes = scratch(&format!("marked-closes{}", mark.len()), &format!("{mark}{prices}"));
        run(&["scan", "-", "--chain", &chain, "--closes", &closes], &format!("{mark}{input}"))
    };
    let plain = scan("");
    assert!(stdout(&plain).contains("\"quotesUsed\": 1"), "{}", stderr(&plain));
    assert_eq!(scan("\u{feff}").stdout, plain.stdout);
}
