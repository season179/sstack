//! Check that a web design checklist is complete, then total it.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::error::Error;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs::File;
use std::io::{self, IsTerminal, Read, Write};
use std::path::Path;
use std::process::ExitCode;
use std::sync::LazyLock;

use regex::Regex;
use serde::de::{Error as _, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use unicode_casefold::UnicodeCaseFold;
use unicode_normalization::UnicodeNormalization;

const LAST_ID: u8 = 32;
const ID_RULE: &str = "Use a string from \"01\" to \"32\"";
const MAX_ERRORS: usize = 50;
const MAX_UNEXPECTED_KEYS: usize = 3;
/// Long enough to show a real path in full.
const MAX_ARG_CHARS: usize = 300;

/// A detail made only of these words (any case or punctuation) says nothing specific.
const FILLER_WORDS: &[&str] = &[
    "a",
    "an",
    "and",
    "applicable",
    "checked",
    "done",
    "evidence",
    "fail",
    "failed",
    "fine",
    "fixme",
    "good",
    "missing",
    "n",
    "na",
    "nil",
    "no",
    "none",
    "not",
    "nothing",
    "null",
    "ok",
    "okay",
    "pass",
    "passed",
    "placeholder",
    "reason",
    "tba",
    "tbd",
    "tested",
    "todo",
    "unknown",
    "unchecked",
    "unverified",
    "verified",
    "x",
    "xx",
    "xxx",
    "yes",
];

/// Characters that render as nothing: format controls, plus Hangul fillers that
/// Unicode classes as letters.
static INVISIBLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[\p{Cf}\u{115f}\u{1160}\u{3164}\u{ffa0}]").expect("pattern is valid")
});
/// Runs of letters and numbers. `\w` would also join combining marks and `_`.
static WORD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[\p{L}\p{N}]+").expect("pattern is valid"));

const USAGE: &str = "usage: validate_checklist [-h] [path]";

const HELP: &str = r#"
Check that a web design checklist is complete, then total it.

  path        UTF-8 JSON file, or - for stdin (default)
  -h, --help  show this help message and exit

Provide one JSON object covering every ID from "01" to "32" exactly once.
Give each ID one result with a specific observation or reason:
  "04": {"pass": "Consistent invoice terminology"}
  "08": {"defect": "Checkbox opens invoice"}
  "25": {"missing": "Still image cannot show hover"}
  "03 13 21": {"na": "No dialogs, live status or photos"}
Defects and missing evidence count as Fail. Only "na" can group IDs,
separated by single spaces.

Example, run from the skill directory:
scripts/validate_checklist - <<'JSON'
{"01 02 03 04 05 06 07 08 09 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31":{"na":"Isolated filter restoration test"},"32":{"pass":"Copied URL restored the price range"}}
JSON

Prints one JSON line to stdout:
{"overall":"Pass","counts":{"Pass":1,"Fail":0,"Not applicable":31},"defects":[],"unverified":[]}

An array of 32 rows also works. Pass takes "evidence", Fail takes "evidence"
or "missing", and Not applicable takes "reason":
  {"id":"01","status":"Pass","evidence":"Both themes have neutral borders"}

Exit codes
  0  Pass
  1  Fail or all 32 checks are Not applicable
  2  Invalid input, usage, build or I/O error. See stderr."#;

/// A JSON value that keeps key order and rejects duplicate keys at any depth.
enum Json {
    /// Null, a boolean or a number, as text for diagnostics.
    Scalar(String),
    String(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl<'de> Deserialize<'de> for Json {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct JsonVisitor;

        impl<'de> Visitor<'de> for JsonVisitor {
            type Value = Json;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a JSON value")
            }

            fn visit_unit<E>(self) -> Result<Json, E> {
                Ok(Json::Scalar("null".into()))
            }

            fn visit_bool<E>(self, value: bool) -> Result<Json, E> {
                Ok(Json::Scalar(value.to_string()))
            }

            fn visit_i64<E>(self, value: i64) -> Result<Json, E> {
                Ok(Json::Scalar(value.to_string()))
            }

            fn visit_u64<E>(self, value: u64) -> Result<Json, E> {
                Ok(Json::Scalar(value.to_string()))
            }

            fn visit_f64<E>(self, value: f64) -> Result<Json, E> {
                Ok(Json::Scalar(value.to_string()))
            }

            fn visit_str<E>(self, value: &str) -> Result<Json, E> {
                Ok(Json::String(value.to_owned()))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Json, A::Error> {
                let mut array = Vec::new();
                while let Some(item) = items.next_element()? {
                    array.push(item);
                }
                Ok(Json::Array(array))
            }

            fn visit_map<A: MapAccess<'de>>(self, mut entries: A) -> Result<Json, A::Error> {
                let mut object = Vec::new();
                let mut seen = HashSet::new();
                while let Some(key) = entries.next_key::<String>()? {
                    if !seen.insert(key.clone()) {
                        let key = quote(&key);
                        return Err(A::Error::custom(format!(
                            "duplicate JSON key {key} in one object"
                        )));
                    }
                    object.push((key, entries.next_value()?));
                }
                Ok(Json::Object(object))
            }
        }

        deserializer.deserialize_any(JsonVisitor)
    }
}

impl Json {
    /// Describe an untrusted value for a diagnostic.
    fn show(&self) -> String {
        match self {
            Json::Scalar(text) => shorten(text.clone()),
            Json::String(text) => quote(text),
            Json::Array(_) => "[...]".into(),
            Json::Object(_) => "{...}".into(),
        }
    }
}

/// Quote untrusted text as printable ASCII.
fn quote(text: &str) -> String {
    shorten(format!("\"{}\"", text.escape_default()))
}

/// Keep diagnostics short. The text must be ASCII.
fn shorten(mut text: String) -> String {
    if text.len() > 60 {
        text.truncate(57);
        text.push_str("...");
    }
    text
}

/// The result of one check. Each has its own status and detail field pair.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Pass,
    Defect,
    Missing,
    NotApplicable,
}

impl Outcome {
    const ALL: [Self; 4] = [Self::Pass, Self::Defect, Self::Missing, Self::NotApplicable];

    fn status(self) -> &'static str {
        match self {
            Self::Pass => "Pass",
            Self::Defect | Self::Missing => "Fail",
            Self::NotApplicable => "Not applicable",
        }
    }

    fn detail_field(self) -> &'static str {
        match self {
            Self::Pass | Self::Defect => "evidence",
            Self::Missing => "missing",
            Self::NotApplicable => "reason",
        }
    }

    fn compact_key(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Defect => "defect",
            Self::Missing => "missing",
            Self::NotApplicable => "na",
        }
    }

    /// Check the detail found under `field`, whose name depends on the format.
    fn check_detail(self, field: &str, detail: &Json) -> Result<(), String> {
        match detail {
            Json::String(text) if is_filler(text) => Err(format!(
                "\"{field}\" needs specific text, not {}",
                quote(text)
            )),
            Json::String(_) => Ok(()),
            _ => Err(format!("\"{field}\" must be a string")),
        }
    }
}

fn is_filler(text: &str) -> bool {
    let folded: String = text.nfkc().case_fold().collect();
    let visible = INVISIBLE.replace_all(&folded, "");
    WORD.find_iter(&visible)
        .all(|word| FILLER_WORDS.contains(&word.as_str()))
}

fn field<'a>(row: &'a [(String, Json)], name: &str) -> Option<&'a Json> {
    row.iter()
        .find_map(|(key, value)| (key == name).then_some(value))
}

/// Read the outcome of one array row, or list its problems apart from its ID.
fn row_outcome(row: &[(String, Json)]) -> Result<Outcome, Vec<String>> {
    let Some(status) = field(row, "status") else {
        return Err(vec!["\"status\" is required".into()]);
    };
    let allowed: Vec<Outcome> = Outcome::ALL
        .into_iter()
        .filter(|outcome| matches!(status, Json::String(text) if text == outcome.status()))
        .collect();
    let Some(status_name) = allowed.first().map(|outcome| outcome.status()) else {
        return Err(vec![format!(
            "unknown status {}. Use Pass, Fail or Not applicable",
            status.show()
        )]);
    };

    let mut problems = Vec::new();
    let mut unexpected: Vec<&str> = row
        .iter()
        .map(|(key, _)| key.as_str())
        .filter(|key| {
            !matches!(*key, "id" | "status")
                && allowed.iter().all(|outcome| outcome.detail_field() != *key)
        })
        .collect();
    if !unexpected.is_empty() {
        unexpected.sort_unstable();
        let hidden = unexpected.len().saturating_sub(MAX_UNEXPECTED_KEYS);
        unexpected.truncate(MAX_UNEXPECTED_KEYS);
        let mut keys: Vec<String> = unexpected.into_iter().map(quote).collect();
        if hidden > 0 {
            keys.push(format!("and {hidden} more"));
        }
        problems.push(format!(
            "unexpected key for {status_name}: {}",
            keys.join(", ")
        ));
    }

    let details: Vec<(Outcome, &Json)> = allowed
        .iter()
        .filter_map(|outcome| Some((*outcome, field(row, outcome.detail_field())?)))
        .collect();
    if details.len() != 1 {
        let wanted: Vec<String> = allowed
            .iter()
            .map(|outcome| format!("\"{}\"", outcome.detail_field()))
            .collect();
        problems.push(format!(
            "{status_name} needs exactly one detail field: {}",
            wanted.join(" or ")
        ));
    }
    problems.extend(details.iter().filter_map(|(outcome, detail)| {
        outcome.check_detail(outcome.detail_field(), detail).err()
    }));

    match details[..] {
        [(outcome, _)] if problems.is_empty() => Ok(outcome),
        _ => Err(problems),
    }
}

/// Read the outcome of one compact entry, or list its problems apart from its IDs.
fn compact_outcome(ids: &str, result: &Json) -> Result<Outcome, Vec<String>> {
    let mut problems = Vec::new();
    if ids.split(' ').any(str::is_empty) {
        problems.push("use single spaces between IDs with no padding".into());
    }
    let single = match result {
        Json::Object(entries) => match &entries[..] {
            [(key, detail)] => Outcome::ALL
                .into_iter()
                .find(|outcome| outcome.compact_key() == key)
                .map(|outcome| (outcome, detail)),
            _ => None,
        },
        _ => None,
    };
    let Some((outcome, detail)) = single else {
        problems.push("needs an object with exactly one key: pass, defect, missing or na".into());
        return Err(problems);
    };
    if outcome != Outcome::NotApplicable && compact_ids(ids).count() > 1 {
        problems.push("only \"na\" may group IDs".into());
    }
    problems.extend(outcome.check_detail(outcome.compact_key(), detail).err());
    if problems.is_empty() {
        Ok(outcome)
    } else {
        Err(problems)
    }
}

fn compact_ids(ids: &str) -> impl Iterator<Item = &str> {
    ids.split(' ').filter(|id| !id.is_empty())
}

/// A check number, written as two digits.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct CheckId(u8);

impl CheckId {
    fn all() -> impl Iterator<Item = Self> {
        (1..=LAST_ID).map(Self)
    }

    fn parse(text: &str) -> Option<Self> {
        Self::all().find(|id| id.to_string() == text)
    }
}

impl fmt::Display for CheckId {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "{:02}", self.0)
    }
}

impl Serialize for CheckId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

/// Collects every problem so that one run reports them all.
#[derive(Default)]
struct Checker {
    outcomes: BTreeMap<CheckId, Outcome>,
    seen: BTreeSet<CheckId>,
    duplicates: BTreeSet<CheckId>,
    errors: Vec<String>,
}

impl Checker {
    fn add_row(&mut self, number: usize, row: &Json) {
        let mut label = format!("item {number}");
        let Json::Object(row) = row else {
            self.errors.push(format!("{label}: must be an object"));
            return;
        };
        let id = match field(row, "id") {
            Some(Json::String(text)) => parse_id(text),
            Some(other) => Err(unknown_id(&other.show())),
            None => Err(format!("\"id\" is required. {ID_RULE}")),
        };
        if let Ok(id) = id {
            label.push_str(&format!(" (id {id})"));
        }
        let outcome = self.keep(&label, row_outcome(row));
        self.add(&label, id, outcome);
    }

    /// Report a problem once per entry, however many IDs share it.
    fn add_compact(&mut self, ids: &str, result: &Json) {
        let label = quote(ids);
        let outcome = self.keep(&label, compact_outcome(ids, result));
        for id in compact_ids(ids) {
            self.add(&label, parse_id(id), outcome);
        }
    }

    /// Return a valid outcome, or record why there is none.
    fn keep(&mut self, label: &str, outcome: Result<Outcome, Vec<String>>) -> Option<Outcome> {
        outcome
            .map_err(|problems| {
                let lines = problems.iter().map(|problem| format!("{label}: {problem}"));
                self.errors.extend(lines);
            })
            .ok()
    }

    fn add(&mut self, label: &str, id: Result<CheckId, String>, outcome: Option<Outcome>) {
        match id {
            Ok(id) => {
                if !self.seen.insert(id) {
                    self.duplicates.insert(id);
                }
                if let Some(outcome) = outcome {
                    self.outcomes.insert(id, outcome);
                }
            }
            Err(problem) => self.errors.push(format!("{label}: {problem}")),
        }
    }

    /// Return one outcome per check, or every problem found.
    fn finish(self) -> Result<BTreeMap<CheckId, Outcome>, String> {
        let absent: Vec<CheckId> = CheckId::all()
            .filter(|id| !self.seen.contains(id))
            .collect();
        let mut errors = Vec::new();
        if !self.duplicates.is_empty() {
            errors.push(format!("duplicate IDs: {}", join_ids(&self.duplicates)));
        }
        if !absent.is_empty() {
            errors.push(format!("missing IDs: {}", join_ids(&absent)));
        }
        errors.extend(self.errors);
        if errors.is_empty() {
            return Ok(self.outcomes);
        }
        if errors.len() > MAX_ERRORS {
            let hidden = errors.len() - MAX_ERRORS;
            errors.truncate(MAX_ERRORS);
            errors.push(format!("... and {hidden} more problems"));
        }
        Err(format!("invalid checklist\n  {}", errors.join("\n  ")))
    }
}

fn parse_id(text: &str) -> Result<CheckId, String> {
    CheckId::parse(text).ok_or_else(|| unknown_id(&quote(text)))
}

fn unknown_id(shown: &str) -> String {
    format!("unknown id {shown}. {ID_RULE}")
}

fn join_ids<'a>(ids: impl IntoIterator<Item = &'a CheckId>) -> String {
    let ids: Vec<String> = ids.into_iter().map(CheckId::to_string).collect();
    ids.join(", ")
}

/// Accept either format: a compact object or an array of rows.
fn validate(document: &Json) -> Result<BTreeMap<CheckId, Outcome>, String> {
    let mut checker = Checker::default();
    match document {
        Json::Array(rows) => {
            for (index, row) in rows.iter().enumerate() {
                checker.add_row(index + 1, row);
            }
        }
        Json::Object(entries) => {
            for (ids, result) in entries {
                checker.add_compact(ids, result);
            }
        }
        Json::Scalar(_) | Json::String(_) => {
            return Err(format!(
                "top level must be one JSON object covering all {LAST_ID} checks (see --help)"
            ));
        }
    }
    checker.finish()
}

#[derive(Serialize)]
struct Counts {
    #[serde(rename = "Pass")]
    pass: usize,
    #[serde(rename = "Fail")]
    fail: usize,
    #[serde(rename = "Not applicable")]
    not_applicable: usize,
}

#[derive(Serialize)]
struct Summary {
    overall: &'static str,
    counts: Counts,
    defects: Vec<CheckId>,
    unverified: Vec<CheckId>,
}

impl Summary {
    fn new(outcomes: &BTreeMap<CheckId, Outcome>) -> Self {
        // The map is sorted, so each list is too.
        let ids_with = |wanted: Outcome| -> Vec<CheckId> {
            outcomes
                .iter()
                .filter(|(_, outcome)| **outcome == wanted)
                .map(|(id, _)| *id)
                .collect()
        };
        let defects = ids_with(Outcome::Defect);
        let unverified = ids_with(Outcome::Missing);
        let counts = Counts {
            pass: ids_with(Outcome::Pass).len(),
            fail: defects.len() + unverified.len(),
            not_applicable: ids_with(Outcome::NotApplicable).len(),
        };
        let overall = if counts.fail > 0 {
            "Fail"
        } else if counts.pass > 0 {
            "Pass"
        } else {
            "Not applicable"
        };
        Self {
            overall,
            counts,
            defects,
            unverified,
        }
    }
}

/// Quote a command-line argument, which could be a whole checklist.
fn show_arg(arg: &OsStr) -> String {
    let text = format!("{arg:?}");
    match text.char_indices().nth(MAX_ARG_CHARS) {
        Some((end, _)) => format!("{}...", &text[..end]),
        None => text,
    }
}

fn open_file(path: &Path) -> Result<File, String> {
    File::open(path).map_err(|error| {
        let shown = show_arg(path.as_os_str());
        let hint = if path
            .as_os_str()
            .as_encoded_bytes()
            .first()
            .is_some_and(|byte| b"{[".contains(byte))
        {
            ". To pass JSON directly, send it through stdin"
        } else {
            ""
        };
        format!("cannot open {shown}: {error}{hint}")
    })
}

fn read_input(path: &Path) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut data = Vec::new();
    if path == Path::new("-") {
        let mut stdin = io::stdin().lock();
        if stdin.is_terminal() {
            return Err("pipe in JSON or provide a file path (see --help)".into());
        }
        stdin
            .read_to_end(&mut data)
            .map_err(|error| format!("cannot read stdin: {error}"))?;
    } else {
        let mut file = open_file(path)?;
        if file.is_terminal() {
            return Err("expected a JSON file, received a terminal".into());
        }
        file.read_to_end(&mut data)
            .map_err(|error| format!("cannot read {}: {error}", show_arg(path.as_os_str())))?;
    }
    Ok(data)
}

fn write_line(text: &str) -> Result<(), String> {
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "{text}")
        .and_then(|()| stdout.flush())
        .map_err(|error| format!("cannot write to stdout: {error}"))
}

/// Validate one checklist and report whether it passed.
fn run(path: &Path) -> Result<bool, Box<dyn Error>> {
    let data = read_input(path)?;
    let text = std::str::from_utf8(&data)
        .map_err(|error| format!("input is not valid UTF-8 (byte {})", error.valid_up_to()))?;
    if text.trim().is_empty() {
        return Err("input is empty. Pipe in JSON or provide a file path (see --help)".into());
    }
    let document: Json =
        serde_json::from_str(text).map_err(|error| format!("invalid JSON: {error}"))?;
    let summary = Summary::new(&validate(&document)?);
    write_line(&serde_json::to_string(&summary)?)?;
    Ok(summary.overall == "Pass")
}

enum Command {
    Help,
    Validate(OsString),
}

fn parse_args(args: impl Iterator<Item = OsString>) -> Result<Command, String> {
    let mut paths = Vec::new();
    let mut unknown = None;
    let mut options_ended = false;
    for arg in args {
        if options_ended || arg == "-" || !arg.as_encoded_bytes().starts_with(b"-") {
            paths.push(arg);
        } else if arg == "--" {
            options_ended = true;
        } else if arg == "-h" || arg == "--help" {
            return Ok(Command::Help);
        } else {
            unknown.get_or_insert(arg);
        }
    }
    if let Some(extra) = unknown.as_ref().or(paths.get(1)) {
        return Err(format!("unrecognized argument {}", show_arg(extra)));
    }
    Ok(Command::Validate(paths.pop().unwrap_or_else(|| "-".into())))
}

fn main() -> ExitCode {
    let result = match parse_args(std::env::args_os().skip(1)) {
        Ok(Command::Help) => write_line(&format!("{USAGE}\n{HELP}"))
            .map(|()| true)
            .map_err(Into::into),
        Ok(Command::Validate(path)) => run(Path::new(&path)),
        Err(problem) => Err(format!("{problem}\n{USAGE}").into()),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            // Nothing useful is left to do if stderr is closed too.
            let _ = writeln!(io::stderr(), "error: {error}");
            ExitCode::from(2)
        }
    }
}
