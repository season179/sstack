//! Offline maths for one capped-loss options trade. No network, no account access, no orders.
pub mod calendar;
pub mod fees;
pub mod input;
pub mod odds;
pub mod scan;
pub mod trade;

use serde::{Serialize, Serializer};

/// Why a request was refused. Each kind has its own exit code.
#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// The input is incomplete, mistyped or in the wrong units. Fix the input.
    Input(String),
    /// The trade could lose more than its stated maximum. Do not trade it.
    Unsafe(String),
    /// The quotes give a trade that can never win or never lose. Recheck them or skip it.
    Quotes(String),
}

impl Error {
    pub fn exit_code(&self) -> u8 {
        match self {
            Error::Input(_) => 2,
            Error::Unsafe(_) => 3,
            Error::Quotes(_) => 4,
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Input(m) => write!(f, "BAD INPUT: {m}"),
            Error::Unsafe(m) => write!(f, "REJECTED: {m}"),
            Error::Quotes(m) => write!(f, "CHECK QUOTES: {m}"),
        }
    }
}

/// Says what was wrong and shows the text just before it, because a column number alone is hard to use.
pub fn parse_json<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, Error> {
    serde_json::from_str(text).map_err(|e| {
        let line: Vec<char> = text.lines().nth(e.line().saturating_sub(1)).unwrap_or("").chars().collect();
        let end = e.column().min(line.len());
        let near: String = line[end.saturating_sub(40)..end].iter().collect();
        Error::Input(format!("{e}, just after: {near}"))
    })
}

pub(crate) fn input_error<T>(message: impl Into<String>) -> Result<T, Error> {
    Err(Error::Input(message.into()))
}

/// Four decimals are plenty for dollars and rates, and keep the output short.
pub(crate) fn rounded<S: Serializer>(value: &f64, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_f64((value * 1e4).round() / 1e4 + 0.0)
}

pub(crate) fn rounded_opt<S: Serializer>(value: &Option<f64>, s: S) -> Result<S::Ok, S::Error> {
    value.map(|v| (v * 1e4).round() / 1e4 + 0.0).serialize(s)
}

pub(crate) fn rounded_all<S: Serializer>(values: &[f64], s: S) -> Result<S::Ok, S::Error> {
    s.collect_seq(values.iter().map(|v| (v * 1e4).round() / 1e4 + 0.0))
}
