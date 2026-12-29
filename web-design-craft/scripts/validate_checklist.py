#!/usr/bin/env python3
"""Check that a web design checklist is complete, then total it."""

import argparse
import json
import os
import re
import sys
import unicodedata

IDS = [f"{number:02d}" for number in range(1, 32)]
DETAIL_FIELDS = {
    "Pass": ("evidence",),
    "Fail": ("evidence", "missing"),
    "Not applicable": ("reason",),
}
COMPACT_FIELDS = {
    "pass": ("Pass", "evidence"),
    "defect": ("Fail", "evidence"),
    "missing": ("Fail", "missing"),
    "na": ("Not applicable", "reason"),
}
MAX_ERRORS = 50

# A detail made only of these words (any case or punctuation) says nothing specific.
FILLER_WORDS = set(
    "a an and applicable checked done evidence fail failed fine fixme good missing n na nil no "
    "none not nothing null ok okay pass passed placeholder reason tba tbd tested todo unknown "
    "unchecked unverified verified x xx xxx yes".split()
)
# Unicode classes these blank characters as letters, but they render as nothing.
BLANK_LETTERS = dict.fromkeys(map(ord, "\u115f\u1160\u3164\uffa0"))

HELP = f"""\
Provide a UTF-8 JSON array with one object per check, "{IDS[0]}" through "{IDS[-1]}".
Each needs an id, a status and one specific observation or reason.

Example rows (supply all {len(IDS)})
  {{"id":"01","status":"Pass","evidence":"Both themes have neutral borders."}}
  {{"id":"08","status":"Fail","evidence":"Checking a row opens its invoice."}}
  {{"id":"21","status":"Not applicable","reason":"Invoices need no photos."}}
  {{"id":"25","status":"Fail","missing":"Need a live view to check hover."}}

Compact example (supply all {len(IDS)}). Only "na" can group IDs with one shared
reason. Separate IDs with a single space.
  {{"03 13 21":{{"na":"No dialog, live indicator or photos"}},
   "02":{{"pass":"One action label"}},
   "08":{{"defect":"Checkbox opens invoice"}},
   "25":{{"missing":"No hover evidence"}}}}

Run with a file or standard input
  python3 scripts/validate_checklist.py results.json
  python3 scripts/validate_checklist.py - < results.json

The JSON summary includes overall, counts, defects and unverified IDs.
Missing evidence counts as Fail. The reviewer judges the evidence.

Exit codes
  0  Pass
  1  Fail or all {len(IDS)} checks are Not applicable
  2  Invalid input, usage or I/O error. See stderr.
"""


class InputError(Exception):
    """A problem with the supplied checklist."""


def show(value):
    """Quote untrusted values and keep diagnostics short."""
    text = ascii(value)
    return text if len(text) <= 60 else text[:57] + "..."


def read_input(path):
    if path == "-":
        if sys.stdin is None or sys.stdin.isatty():
            raise InputError("pipe in JSON or provide a file path (see --help)")
        return sys.stdin.buffer.read()
    with open(path, "rb") as stream:
        if stream.isatty():
            raise InputError("expected a JSON file, received a terminal")
        return stream.read()


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise InputError(f"duplicate JSON key {show(key)} in one object")
        result[key] = value
    return result


def reject_constant(name):
    raise InputError(f"{name} is not valid JSON")


def parse(data):
    try:
        return json.loads(
            data.decode("utf-8"),
            object_pairs_hook=unique_object,
            parse_constant=reject_constant,
        )
    except UnicodeDecodeError as error:
        raise InputError(f"input is not valid UTF-8 (byte {error.start})") from error
    except RecursionError as error:
        raise InputError("JSON is nested too deeply") from error
    except ValueError as error:  # Includes JSONDecodeError and oversized integers.
        raise InputError(f"invalid JSON: {error}") from error


def is_filler(text):
    text = unicodedata.normalize("NFKC", text).translate(BLANK_LETTERS).casefold()
    visible = "".join(c for c in text if unicodedata.category(c) != "Cf")
    return all(word in FILLER_WORDS for word in re.findall(r"[^\W_]+", visible))


def row_errors(row):
    """Return the problems in one row, apart from its ID."""
    status = row.get("status")
    if not isinstance(status, str) or status not in DETAIL_FIELDS:
        if "status" not in row:
            return ['"status" is required']
        return [f"unknown status {show(status)}. Use Pass, Fail or Not applicable"]

    errors = []
    allowed = DETAIL_FIELDS[status]
    unexpected = sorted(set(row) - {"id", "status", *allowed})
    if unexpected:
        errors.append(f"unexpected key for {status}: {', '.join(map(show, unexpected))}")

    details = [field for field in allowed if field in row]
    if len(details) != 1:
        wanted = " or ".join(f'"{field}"' for field in allowed)
        errors.append(f"{status} needs exactly one detail field: {wanted}")
    for field in details:
        if not isinstance(row[field], str):
            errors.append(f'"{field}" must be a string')
        elif is_filler(row[field]):
            errors.append(f'"{field}" needs specific text, not {show(row[field])}')
    return errors


def expand(document):
    """Turn a compact object into rows. Leave any other input for validate()."""
    if not isinstance(document, dict):
        return document
    rows = []
    for ids, result in document.items():
        if (
            not isinstance(result, dict)
            or len(result) != 1
            or not result.keys() <= COMPACT_FIELDS.keys()
        ):
            raise InputError(
                f"{show(ids)} needs an object with exactly one key: pass, defect, missing or na"
            )
        [(kind, detail)] = result.items()
        check_ids = ids.split(" ")
        if "" in check_ids:
            raise InputError(f"{show(ids)}: use single spaces between IDs with no padding")
        if len(check_ids) > 1 and kind != "na":
            raise InputError(f'{show(ids)}: only "na" may group IDs')
        status, field = COMPACT_FIELDS[kind]
        rows.extend({"id": check_id, "status": status, field: detail} for check_id in check_ids)
    return rows


def validate(rows):
    if not isinstance(rows, list):
        raise InputError(f"top level must be a JSON array of {len(IDS)} objects or a compact object")

    errors = []
    seen = set()
    duplicates = set()
    for position, row in enumerate(rows, 1):
        label = f"item {position}"
        if not isinstance(row, dict):
            errors.append(f"{label}: must be an object")
            continue
        check_id = row.get("id")
        if not isinstance(check_id, str) or check_id not in IDS:
            problem = f"unknown id {show(check_id)}" if "id" in row else '"id" is required'
            errors.append(f'{label}: {problem}. Use a string from "{IDS[0]}" to "{IDS[-1]}"')
        else:
            label += f" (id {check_id})"
            if check_id in seen:
                duplicates.add(check_id)
            seen.add(check_id)
        errors.extend(f"{label}: {problem}" for problem in row_errors(row))

    absent = [check_id for check_id in IDS if check_id not in seen]
    if absent:
        errors.insert(0, f"missing IDs: {', '.join(absent)}")
    if duplicates:
        errors.insert(0, f"duplicate IDs: {', '.join(sorted(duplicates))}")
    if errors:
        hidden = len(errors) - MAX_ERRORS
        if hidden > 0:
            errors[MAX_ERRORS:] = [f"... and {hidden} more problems"]
        raise InputError("invalid checklist\n  " + "\n  ".join(errors))


def summarize(rows):
    counts = {status: 0 for status in DETAIL_FIELDS}
    for row in rows:
        counts[row["status"]] += 1
    if counts["Fail"]:
        overall = "Fail"
    elif counts["Pass"]:
        overall = "Pass"
    else:
        overall = "Not applicable"
    failed = [row for row in rows if row["status"] == "Fail"]
    return {
        "overall": overall,
        "counts": counts,
        "defects": sorted(row["id"] for row in failed if "evidence" in row),
        "unverified": sorted(row["id"] for row in failed if "missing" in row),
    }


def write_output(summary):
    if sys.stdout is None:
        raise InputError("stdout is closed")
    try:
        print(json.dumps(summary, separators=(",", ":")), flush=True)
    except OSError:
        # Stop Python from retrying the failed flush, with a traceback, at exit.
        with open(os.devnull, "wb") as sink:
            os.dup2(sink.fileno(), sys.stdout.fileno())
        raise


def main():
    parser = argparse.ArgumentParser(
        description=__doc__,
        epilog=HELP,
        formatter_class=argparse.RawDescriptionHelpFormatter,
        allow_abbrev=False,
    )
    parser.add_argument(
        "path", nargs="?", default="-", help="JSON file, or - for stdin (default)"
    )
    args = parser.parse_args()
    try:
        rows = expand(parse(read_input(args.path)))
        validate(rows)
        summary = summarize(rows)
        write_output(summary)
    except (InputError, OSError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 2
    return 0 if summary["overall"] == "Pass" else 1


if __name__ == "__main__":
    sys.exit(main())
