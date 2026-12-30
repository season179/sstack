use optcalc::{Error, calendar::read_closes, input::TradeInput, odds, parse_json, scan, trade};
use std::io::Read;
use std::process::ExitCode;

const HELP: &str = r#"optcalc: offline maths for one capped-loss options trade.
No network, no account access, no orders. Prints JSON.
Fees are estimates from moomoo Malaysia's fixed plan, 30 Dec 2026. If your broker
charges more to open and close the trade, add the whole difference as "slip".

USAGE
  scripts/optcalc.sh trade INPUT                    worst case, best case, fees, limits
  scripts/optcalc.sh odds INPUT [--closes FILE]     estimated win rate and average result
  scripts/optcalc.sh scan INPUT --chain CSV --closes FILE   screen saved quotes, best first

  INPUT is a JSON file, or - to read standard input.
  FILE holds daily closes, oldest first, ending the session before the day being priced. Best is a CSV
  with the date first and the close last: its dates are checked. Also takes a JSON array or one number per line.

TRADE INPUT
  {"underlying":"XSP","spot":682,"expiry":"2027-02-19","settle":"cash","account":5000,"openRisk":0,"legs":[
    {"side":"sell","type":"put","strike":675,"price":10.58},
    {"side":"buy","type":"put","strike":673,"price":10.00}]}

  price       dollars PER SHARE at a quote you can get: sell at the bid, buy at the ask
  settle      "close" (closed before expiry, closing fees reserved) or "cash" (XSP held to the end)
  qty         contracts per leg, default 1. One row per option: never repeat a row. Standard 100-share contracts only
  expiry      on the trade, or on each leg for a calendar or diagonal
  account     account value now. Limits are 3% per trade and 10% in total
  openRisk    worst case of trades already open or waiting to fill. 0 only if there are none
  net         optional live quote for ONE whole spread per share: + credit, - debit
  typicalWin  optional dollars kept on a normal win, when the plan is to exit early
  winRate     optional, 0 to 1: adds the average result
  slip        optional extra dollars for the whole position: worse fills, or fees above the estimate
  stockOrEtf  true once you have confirmed it. Needed for calendars and diagonals only

ODDS INPUT
  {"trade":{...as above...},"iv":0.18,"days":52,"sessions":35}
  iv = implied volatility near the sold strike, days = calendar days, sessions = trading days.
  "cash" is estimated at settlement, "close" at the last session before expiry.
  Optional exitCost, "close" only: dollars given up crossing the quotes when closing.
  exitMayNotFill = share of past moves where closing would break neverPayMoreToClose, counted as the full loss.
  Not for calendars, diagonals, profit targets or stops.

SCAN INPUT
  {"underlying":"IWM","spot":267.21,"asOf":"2026-12-29 10:25","settle":"close","account":5000,"openRisk":0}
  asOf is New York time. Closes must end the session before that day.
  Optional: maxWidth (default 5), top (3), minOpenInterest (0), slip (0).
  CSV columns: expiry,type,strike,bid,ask,iv and, if you have them, quote_time,open_interest,underlying.
  Screens long options, vertical spreads, iron condors and iron butterflies with equal sides. Drops quotes over
  15 minutes old, never mixes legs quoted over a minute apart, and refuses quotes from another day.

EXIT CODES
  0 done   2 bad input, fix it   3 can lose more than it appears, do not trade   4 quotes make no sense, or it cannot win
"#;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "--help" || a == "-h") {
        print!("{HELP}");
        return ExitCode::SUCCESS;
    }
    match run(&args) {
        Ok(json) => {
            println!("{json}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(e.exit_code())
        }
    }
}

fn run(args: &[String]) -> Result<String, Error> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["trade", source] => to_json(&trade::analyse(TradeInput::from_json(&read(source)?)?)?),
        ["odds", source] => to_json(&odds::odds(parse_json(&read(source)?)?)?),
        ["odds", source, "--closes", file] => {
            let mut input: odds::OddsInput = parse_json(&read(source)?)?;
            if !input.closes.is_empty() {
                return Err(Error::Input("closes are given twice: in the input and in --closes".into()));
            }
            let history = read_closes(&read(file)?)?;
            (input.closes, input.closes_end) = (history.prices, history.end);
            to_json(&odds::odds(input)?)
        }
        ["scan", source, "--chain", chain, "--closes", file] | ["scan", source, "--closes", file, "--chain", chain] => {
            let input: scan::ScanInput = parse_json(&read(source)?)?;
            to_json(&scan::scan(&input, &read(chain)?, &read_closes(&read(file)?)?)?)
        }
        _ => Err(Error::Input(format!("unknown command {:?}. Run with --help", args.join(" ")))),
    }
}

fn read(source: &str) -> Result<String, Error> {
    let mut text = String::new();
    let result = match source {
        "-" => std::io::stdin().read_to_string(&mut text).map(|_| text),
        path => std::fs::read_to_string(path),
    };
    // Spreadsheets often save CSV files with an invisible marker first, which would hide the first column's name.
    result.map(|t| t.strip_prefix('\u{feff}').map(String::from).unwrap_or(t)).map_err(|e| {
        Error::Input(format!("cannot read {source:?}: {e}. INPUT is a file path, or - for standard input"))
    })
}

fn to_json<T: serde::Serialize>(value: &T) -> Result<String, Error> {
    serde_json::to_string_pretty(value).map_err(|e| Error::Input(e.to_string()))
}
