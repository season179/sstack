//! Dates, New York trading days and price history files.
use crate::input::is_date;
use crate::{Error, input_error};

/// Days since 1 March of year 0. Only differences matter.
pub(crate) fn day_number(date: &str) -> Option<i64> {
    let part = |r: std::ops::Range<usize>| date.get(r)?.parse::<i64>().ok();
    if !is_date(date) {
        return None;
    }
    Some(civil(part(0..4)?, part(5..7)?, part(8..10)?))
}

/// One second, in the microseconds that `time_number` counts.
pub(crate) const SECOND: i64 = 1_000_000;

/// Microseconds since the same start, from "2026-12-29 10:25", "2026-12-29T10:25:07" or with a fraction of a second.
pub(crate) fn time_number(time: &str) -> Option<i64> {
    let day = day_number(time.get(0..10)?)?;
    let digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    let two = |t: &str, below: i64| {
        if t.len() == 2 && digits(t) { t.parse::<i64>().ok().filter(|v| *v < below) } else { None }
    };
    let mut parts = time.get(10..)?.strip_prefix([' ', 'T'])?.split(':');
    let (hour, minute) = (two(parts.next()?, 24)?, two(parts.next()?, 60)?);
    // Fractions matter: two quotes can be just over a minute apart, or update twice within a second.
    let micros = |t: &str| format!("{t:0<6}")[..6].parse::<i64>().ok();
    let (second, fraction) = match parts.next() {
        None => (0, 0),
        Some(text) => match text.split_once('.') {
            Some((whole, fraction)) if digits(fraction) => (two(whole, 60)?, micros(fraction)?),
            Some(_) => return None,
            None => (two(text, 60)?, 0),
        },
    };
    if parts.next().is_some() {
        None
    } else {
        Some((((day * 24 + hour) * 60 + minute) * 60 + second) * SECOND + fraction)
    }
}

/// 0 is Monday. 1 March of year 0 was a Wednesday.
fn weekday(day: i64) -> i64 {
    (day + 2).rem_euclid(7)
}

fn civil(year: i64, month: i64, day: i64) -> i64 {
    let (y, m) = if month > 2 { (year, month - 3) } else { (year - 1, month + 9) };
    365 * y + y / 4 - y / 100 + y / 400 + (153 * m + 2) / 5 + day - 1
}

fn year_of(day: i64) -> i64 {
    let guess = day * 400 / 146_097;
    (guess - 1..=guess + 2).rev().find(|y| civil(*y, 1, 1) <= day).unwrap_or(guess)
}

/// Full-day New York Stock Exchange holidays, by its published rules.
fn holidays(year: i64) -> Vec<i64> {
    let nth = |month, wanted: i64, n: i64| {
        let first = civil(year, month, 1);
        first + (wanted - weekday(first)).rem_euclid(7) + 7 * (n - 1)
    };
    let observed = |month, day| {
        let d = civil(year, month, day);
        d + match weekday(d) {
            5 => -1,
            6 => 1,
            _ => 0,
        }
    };
    let new_year = civil(year, 1, 1);
    // Easter Sunday, by the anonymous Gregorian method.
    let (a, b, c) = (year % 19, year / 100, year % 100);
    let h = (19 * a + b - b / 4 - (b - (b + 8) / 25 + 1) / 3 + 15) % 30;
    let l = (32 + 2 * (b % 4) + 2 * (c / 4) - h - c % 4) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let k = h + l - 7 * m + 114;
    let easter = civil(year, k / 31, k % 31 + 1);
    let mut all = vec![
        // A Saturday New Year's Day is not moved to the Friday before.
        if weekday(new_year) == 6 { new_year + 1 } else { new_year },
        nth(1, 0, 3),
        nth(2, 0, 3),
        easter - 2,
        nth(6, 0, 1) - 7,
        observed(7, 4),
        nth(9, 0, 1),
        nth(11, 3, 4),
        observed(12, 25),
    ];
    // Juneteenth became an exchange holiday in 2022.
    if year >= 2022 {
        all.push(observed(6, 19));
    }
    all
}

/// Whether the New York Stock Exchange has a regular session that day. Ignores one-off closures.
pub(crate) fn is_session(day: i64) -> bool {
    weekday(day) < 5 && !holidays(year_of(day)).contains(&day)
}

/// Trading days after `start`, up to and including `end`.
pub(crate) fn sessions_after(start: i64, end: i64) -> usize {
    let closed: Vec<i64> = (year_of(start)..=year_of(end)).flat_map(holidays).collect();
    (start + 1..=end).filter(|d| weekday(*d) < 5 && !closed.contains(d)).count()
}

/// The same for dates such as "2026-12-29".
pub fn sessions_between(from: &str, to: &str) -> Option<usize> {
    Some(sessions_after(day_number(from)?, day_number(to)?))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Closes {
    pub prices: Vec<f64>,
    /// Date of the last close, if the file has dates.
    pub end: Option<String>,
}

/// Reads daily closes: a JSON array, one number per line, or a CSV with the date first and the close last.
pub fn read_closes(text: &str) -> Result<Closes, Error> {
    if text.trim_start().starts_with('[') {
        let prices = serde_json::from_str(text).map_err(|e| Error::Input(format!("closes: {e}")))?;
        return Ok(Closes { prices, end: None });
    }
    let mut lines = text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()).peekable();
    if let Some((_, header)) =
        lines.next_if(|(_, l)| l.contains(',') && !l.trim_start().starts_with(|c: char| c.is_ascii_digit()))
    {
        let last = header.rsplit(',').next().unwrap_or("").trim().to_lowercase();
        if !last.contains("close") {
            return input_error(format!("closes: the last CSV column must be the close, found {last:?}"));
        }
    }
    let dated = lines.peek().is_some_and(|(_, l)| l.contains(','));
    let (mut prices, mut days, mut end) = (Vec::new(), Vec::<i64>::new(), None);
    for (i, line) in lines {
        let bad = |what: &str| Error::Input(format!("closes: line {} {what}: {:?}", i + 1, line.trim()));
        match line.rsplit(',').next().unwrap_or("").trim().parse::<f64>() {
            Ok(v) if v.is_finite() => prices.push(v),
            _ => return Err(bad("is not a number")),
        }
        if line.contains(',') != dated {
            return Err(bad("must have a date like the other lines, or none may"));
        }
        if !dated {
            continue;
        }
        let date = line.split(',').next().unwrap_or("").trim().get(0..10).unwrap_or("");
        let day = day_number(date).ok_or_else(|| bad("must start with a date"))?;
        if let Some(before) = days.last() {
            if day <= *before {
                return Err(bad("is out of order or repeated. Oldest first"));
            }
            // The longest closure since 1933 was 11 to 14 September 2001.
            if day - before > 7 {
                return Err(bad("follows a gap of over a week"));
            }
        }
        // Holidays have changed over the years, so only recent ones are checked.
        if weekday(day) > 4 || year_of(day) >= 2022 && !is_session(day) {
            return Err(bad("is a day the market was closed"));
        }
        days.push(day);
        end = Some(date.to_string());
    }
    if let (Some(first), Some(last)) = (days.first(), days.last()) {
        let (expected, found) = (sessions_after(*first, *last), days.len() - 1);
        // One-off closures are well under 1% of days.
        if expected.saturating_sub(found) * 100 > expected {
            return input_error(format!(
                "closes: {} of {expected} trading days are missing, so these are not daily closes",
                expected - found
            ));
        }
    }
    Ok(Closes { prices, end })
}

/// A history must end at the last session before the day being priced: later is hindsight, earlier misses moves.
pub(crate) fn check_end(end: &str, today: i64) -> Result<(), Error> {
    let Some(last) = day_number(end) else { return input_error(format!("closes end on an impossible date {end:?}")) };
    if last >= today {
        return input_error(format!("closes run to {end}, but must stop before the day being priced"));
    }
    match sessions_after(last, today - 1) {
        0 => Ok(()),
        missed => {
            input_error(format!("closes stop at {end}, {missed} trading day(s) too early for the day being priced"))
        }
    }
}
