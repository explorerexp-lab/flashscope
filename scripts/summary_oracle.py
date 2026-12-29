"""Offline, table-driven reference cases for the fixture summary contract."""
import argparse
import json
import runpy
from itertools import product
from pathlib import Path

MAX = str(2**64 - 1)
STATES = ("completed", "cancelled", "failed", "interrupted", "refused")
VERDICTS = ("unknown", "passed_scope", "unsafe", "attention", "incomplete")

# Expected results for completed, interrupted/cancelled/failed, and refused.
# None means no verdict can make the evidence structurally valid.
ROWS = (
    ("inspect", None, 0, 0, (), "unknown", "incomplete", "incomplete"),
    ("no-smart", None, 0, 0, ("telemetry_unavailable",), "unknown", "incomplete", None),
    ("empty", 4, 0, 0, (), "incomplete", "incomplete", "incomplete"),
    ("full", 4, 4, 0, (), "passed_scope", "incomplete", None),
    ("gap", 4, 3, 0, (), "incomplete", "incomplete", None),
    ("missing", 4, 2, 0, ("missing_payload",), "incomplete", "incomplete", None),
    ("read", 4, 1, 0, ("read_error",), "attention", "attention", None),
    ("alias", 4, 0, 0, ("address_alias",), "unsafe", "unsafe", None),
    ("mismatch", 4, 3, 1, ("data_mismatch",), "unsafe", "unsafe", None),
    ("mixed", 4, 1, 1, ("read_error", "data_mismatch"), "unsafe", "unsafe", None),
    ("mixed-reverse", 4, 1, 1, ("data_mismatch", "read_error"), "unsafe", "unsafe", None),
    ("alias-gap", 4, 1, 0, ("missing_payload", "address_alias"), "unsafe", "unsafe", None),
    ("duplicate", 4, 0, 0, ("read_error", "read_error"), None, None, None),
    ("unflagged", 4, 3, 1, (), None, None, None),
    ("false-flag", 4, 4, 0, ("data_mismatch",), None, None, None),
    ("false-gap", 4, 4, 0, ("missing_payload",), None, None, None),
    ("max", MAX, MAX, 0, (), "passed_scope", "incomplete", None),
    ("overflow", MAX, MAX, 1, ("data_mismatch",), None, None, None),
)


def inputs():
    for name, plan, good, bad, codes, done, stopped, refused in ROWS:
        for state in STATES:
            expected = {"completed": done, "refused": refused}.get(state, stopped)
            yield f"{name}/{state}", expected, {
                "schema_version": 1, "source": "fixture", "state": state,
                "operation": "inspect" if plan is None else "verify",
                "reported_bytes": MAX, "planned_bytes": None if plan is None else str(plan),
                "verified_bytes": str(good), "mismatch_bytes": str(bad), "findings": list(codes),
            }

    base = dict(schema_version=1, source="fixture", state="completed", operation="verify",
                reported_bytes="4", planned_bytes="4", verified_bytes="4",
                mismatch_bytes="0", findings=[])
    yield "unknown-size", "passed_scope", dict(base, reported_bytes=None)
    yield "small-device", None, dict(base, reported_bytes="3")
    yield "zero-plan", None, dict(base, planned_bytes="0", verified_bytes="0")
    yield "missing-key", None, {k: v for k, v in base.items() if k != "reported_bytes"}
    for field, value in product(("reported_bytes", "planned_bytes", "verified_bytes",
                                 "mismatch_bytes"),
                                ("04", "+4", "-4", "4 ", "4\n", "4e0", "４", str(2**64), 4, True)):
        yield f"{field}/{value!r}", None, dict(base, **{field: value})


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--jsonl", action="store_true", help="emit vectors without running checks")
    args = parser.parse_args()
    validate = None if args.jsonl else runpy.run_path(str(Path(__file__).with_name("check.py")))["validate"]
    seen = set()
    accepted = 0
    for name, expected, data in inputs():
        for claimed in VERDICTS:
            key = f"{name}/{claimed}"
            if key in seen:
                raise ValueError(f"duplicate case {key}")
            seen.add(key)
            summary = dict(data, verdict=claimed)
            valid = claimed == expected
            if args.jsonl:
                print(json.dumps(dict(id=key, summary=summary, accept=valid)))
                continue
            try:
                validate(summary)
            except ValueError:
                actual = False
            else:
                actual = True
            if actual != valid:
                raise AssertionError(f"{key}: expected acceptance={valid}, got {actual}")
            accepted += int(actual)
    if not args.jsonl:
        print(f"OK: {len(seen)} cases ({accepted} accepted, {len(seen)-accepted} rejected)")


if __name__ == "__main__":
    main()
