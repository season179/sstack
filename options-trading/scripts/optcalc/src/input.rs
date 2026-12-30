//! What the caller types, and the strict checks that turn it into a usable trade.
use crate::{Error, input_error};
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Put,
    Call,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Settle {
    /// Closed before expiry: closing fees are reserved.
    Close,
    /// XSP held to cash settlement: no closing order.
    Cash,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LegInput {
    pub side: Side,
    #[serde(rename = "type")]
    pub kind: Kind,
    pub strike: f64,
    pub price: f64,
    #[serde(default = "one")]
    pub qty: u32,
    pub expiry: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TradeInput {
    pub underlying: String,
    pub spot: f64,
    pub expiry: Option<String>,
    pub settle: Settle,
    pub legs: Vec<LegInput>,
    pub net: Option<f64>,
    pub typical_win: Option<f64>,
    pub account: f64,
    /// Required, so that forgetting open trades cannot pass the total limit.
    pub open_risk: f64,
    pub win_rate: Option<f64>,
    #[serde(default)]
    pub slip: f64,
    /// Confirmed American-style options on a stock or ETF. Needed for calendars and diagonals.
    #[serde(default)]
    pub stock_or_etf: bool,
}

fn one() -> u32 {
    1
}

/// A leg whose every field has been checked.
#[derive(Debug, Clone)]
pub struct Leg {
    pub side: Side,
    pub kind: Kind,
    pub strike: f64,
    pub price: f64,
    pub qty: u32,
    /// ISO dates compare correctly as text.
    pub expiry: String,
}

impl Leg {
    /// Contracts held: positive when bought, negative when sold.
    pub fn signed_qty(&self) -> f64 {
        match self.side {
            Side::Buy => f64::from(self.qty),
            Side::Sell => -f64::from(self.qty),
        }
    }

    /// Value per share if settled with the underlying at `price`.
    pub fn intrinsic(&self, price: f64) -> f64 {
        match self.kind {
            Kind::Call => price - self.strike,
            Kind::Put => self.strike - price,
        }
        .max(0.0)
    }

    /// Black-Scholes value per share with no interest. `left` is the volatility still to come, 0 at expiry.
    pub fn value(&self, price: f64, left: f64) -> f64 {
        let distance = (price / self.strike).ln();
        if left <= 0.0 || distance.abs() > 8.0 * left {
            return self.intrinsic(price);
        }
        let d = distance / left + left / 2.0;
        let call = price * normal_below(d) - self.strike * normal_below(d - left);
        match self.kind {
            Kind::Call => call.max(0.0),
            Kind::Put => (call - price + self.strike).max(0.0),
        }
    }
}

/// Chance that a standard normal value is below `x`. Abramowitz and Stegun 26.2.17, accurate to 1e-7.
fn normal_below(x: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.231_641_9 * x.abs());
    let series =
        t * (0.319_381_530 + t * (-0.356_563_782 + t * (1.781_477_937 + t * (-1.821_255_978 + t * 1.330_274_429))));
    let tail = (-x * x / 2.0).exp() / (2.0 * std::f64::consts::PI).sqrt() * series;
    if x >= 0.0 { 1.0 - tail } else { tail }
}

/// Whether `text` is a real calendar date written as 2027-02-19.
pub fn is_date(text: &str) -> bool {
    let b = text.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let number = |range: std::ops::Range<usize>| -> Option<u32> {
        let part = text.get(range)?;
        if part.bytes().all(|c| c.is_ascii_digit()) { part.parse().ok() } else { None }
    };
    let (Some(year), Some(month), Some(day)) = (number(0..4), number(5..7), number(8..10)) else {
        return false;
    };
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let last = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=last).contains(&day)
}

fn is_ticker(text: &str) -> bool {
    let mut chars = text.chars();
    chars.next().is_some_and(|c| c.is_ascii_uppercase())
        && text.len() <= 6
        && chars.all(|c| c.is_ascii_uppercase() || c == '.')
}

/// European-style index options: they cannot be exercised early, so one can be worth less than exercising would bring.
/// Not a full list, so a calendar must also say `stockOrEtf`.
const EUROPEAN: [&str; 21] = [
    "XSP", "SPX", "SPXW", "NANOS", "NDX", "NDXP", "XND", "RUT", "RUTW", "MRUT", "VIX", "VIXW", "DJX", "XEO", "CBTX",
    "MXEA", "MXEF", "MXACW", "MXUSA", "MXWLD", "SPESG",
];

pub(crate) fn is_european(underlying: &str) -> bool {
    EUROPEAN.contains(&underlying)
}

/// Whether an American-style option is offered well below what exercising it at once would bring.
/// No margin beyond rounding: on a cheap option even a few cents would invent a profit.
pub(crate) fn too_cheap(kind: Kind, strike: f64, ask: f64, spot: f64) -> bool {
    let exercise = if kind == Kind::Call { spot - strike } else { strike - spot };
    exercise - ask > 0.005 + 1e-9
}

/// The checks a trade and a scan share.
pub(crate) fn check_basics(
    underlying: &str,
    settle: Settle,
    above_zero: [(&str, f64); 2],
    not_negative: [(&str, f64); 2],
) -> Result<(), Error> {
    if !is_ticker(underlying) {
        return input_error(format!("underlying must be one ticker such as \"SPY\", received {underlying:?}"));
    }
    for (name, value) in above_zero {
        if value <= 0.0 {
            return input_error(format!("{name} must be above 0, received {value}"));
        }
    }
    for (name, value) in not_negative {
        if value < 0.0 {
            return input_error(format!("{name} must be 0 or more, received {value}"));
        }
    }
    if settle == Settle::Cash && underlying != "XSP" {
        return input_error(format!(
            "only XSP may be held to cash settlement; use \"settle\":\"close\" for {underlying}"
        ));
    }
    Ok(())
}

impl TradeInput {
    pub fn from_json(text: &str) -> Result<Self, Error> {
        crate::parse_json(text)
    }

    /// Checks everything that does not need the trade's shape.
    pub fn checked_legs(&self) -> Result<Vec<Leg>, Error> {
        check_basics(
            &self.underlying,
            self.settle,
            [("spot", self.spot), ("account", self.account)],
            [("openRisk", self.open_risk), ("slip", self.slip)],
        )?;
        if let Some(rate) = self.win_rate.filter(|r| !(0.0..=1.0).contains(r)) {
            return input_error(format!("winRate must be from 0 to 1 (72% is 0.72), received {rate}"));
        }
        if let Some(win) = self.typical_win.filter(|w| *w <= 0.0) {
            return input_error(format!("typicalWin must be dollars above 0, received {win}"));
        }
        if self.legs.is_empty() {
            return input_error("legs must list at least one option");
        }
        let legs = self.legs.iter().enumerate().map(|(i, leg)| self.checked_leg(i + 1, leg));
        let legs = legs.collect::<Result<Vec<Leg>, Error>>()?;
        // Repeated rows would hide how many spreads there are, and `net` and the closing limit are per spread.
        let same = |a: &Leg, b: &Leg| a.kind == b.kind && a.strike == b.strike && a.expiry == b.expiry;
        if let Some((i, leg)) = legs.iter().enumerate().find(|(i, a)| legs[..*i].iter().any(|b| same(a, b))) {
            return input_error(format!(
                "leg {}: the {} option is listed twice. Use one row per option and put the number of contracts in qty",
                i + 1,
                leg.strike
            ));
        }
        Ok(legs)
    }

    fn checked_leg(&self, number: usize, leg: &LegInput) -> Result<Leg, Error> {
        let LegInput { side, kind, strike, price, qty, ref expiry } = *leg;
        if strike <= 0.0 {
            return input_error(format!("leg {number}: strike must be above 0, received {strike}"));
        }
        if price <= 0.0 {
            return input_error(format!(
                "leg {number}: price must be above 0, received {price}. No live quote means no trade"
            ));
        }
        let ceiling = if kind == Kind::Call { self.spot } else { strike };
        if price >= ceiling {
            return input_error(format!(
                "leg {number}: price {price} is impossible per share (limit {ceiling}). Is it per contract? Divide by 100"
            ));
        }
        if qty == 0 {
            return input_error(format!("leg {number}: qty must be 1 or more"));
        }
        let Some(expiry) = expiry.as_ref().or(self.expiry.as_ref()).filter(|d| is_date(d)) else {
            return input_error(format!(
                "leg {number}: needs an expiry such as \"2027-02-19\", on the leg or the trade"
            ));
        };
        Ok(Leg { side, kind, strike, price, qty, expiry: expiry.clone() })
    }
}
