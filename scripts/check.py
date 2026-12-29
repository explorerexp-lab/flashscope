"""Offline documentation checks. No dependencies, storage discovery or subprocesses."""
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def require(ok, message):
    if not ok:
        raise ValueError(message)


def unique_pairs(items):
    require(len(dict(items)) == len(items), "duplicate key")
    return dict(items)


def read(path):
    return json.loads(path.read_text(encoding="utf-8"), object_pairs_hook=unique_pairs)


schema = read(ROOT / "contracts/summary.schema.json")
props = schema["properties"]


def validate(x):
    require(isinstance(x, dict) and set(x) == set(props) == set(schema["required"]), "keys")
    require(type(x["schema_version"]) is int and x["schema_version"] == 1, "version")
    for key, spec in props.items():
        if "enum" in spec:
            require(x[key] in spec["enum"], key)
    require(x["source"] == "fixture", "fixture source")
    codes = x["findings"]
    require(isinstance(codes, list) and all(c in props["findings"]["items"]["enum"]
                                          for c in codes), "codes")
    require(len(set(codes)) == len(codes), "repeated code")
    counts = []
    for key in ("reported_bytes", "planned_bytes", "verified_bytes", "mismatch_bytes"):
        val = x[key]
        if val is None and key in ("reported_bytes", "planned_bytes"):
            counts.append(None)
            continue
        require(type(val) is str and re.fullmatch(schema["$defs"]["bytes"]["pattern"], val)
                and int(val) < 2**64, key)
        counts.append(int(val))
    size, plan, good, bad = counts
    inspect = x["operation"] == "inspect"
    if inspect:
        require(plan is None and good == bad == 0 and
                set(codes) <= {"telemetry_unavailable"}, "inspection")
    else:
        require(plan and (size is None or plan <= size) and good + bad <= plan, "coverage")
        require("telemetry_unavailable" not in codes, "telemetry scope")
        require("missing_payload" not in codes or good + bad < plan, "missing range")
    require(bool(bad) == ("data_mismatch" in codes), "mismatch")
    if x["state"] == "refused":
        require(not (good or bad or codes), "refusal")
    if bad or "address_alias" in codes:
        result = "unsafe"
    elif "read_error" in codes:
        result = "attention"
    elif x["state"] != "completed" or (not inspect and good != plan):
        result = "incomplete"
    elif inspect:
        result = "unknown"
    else:
        result = "passed_scope"
    require(x["verdict"] == result, "wrong verdict")


cases = {p.stem: read(p) for p in (ROOT / "fixtures").glob("*.json")}
require({"unknown", "verified", "partial", "alias", "corruption", "read-error",
         "blocked", "missing"} <= cases.keys(), "missing fixture")
for case in cases.values():
    validate(case)
invalid = [dict(cases["verified"], **delta) for delta in (
    {"reported_bytes": str(2**64)}, {"source": "observed"}, {"verified_bytes": "01"},
    {"extra": 1}, {"verified_bytes": "2"}, {"schema_version": True},
    {"findings": ["missing_payload"]}, {"findings": ["read_error", "read_error"]},
    {"state": "interrupted"}, {"planned_bytes": None}, {"mismatch_bytes": "1"})]
invalid.append(dict(cases["corruption"], verdict="incomplete"))
for case in invalid:
    try:
        validate(case)
    except ValueError:
        continue
    raise ValueError("invalid example accepted")
docs = sorted(ROOT.glob("*.md"))
for folder in ("docs", ".github", "tests"):
    docs.extend(sorted((ROOT / folder).rglob("*.md")))
backlog = (ROOT / "docs/backlog.md").read_text(encoding="utf-8")
tickets = re.findall(r"^(?:### |\| )(FS-\d{3}) ", backlog, re.M)
require(len(set(tickets)) == len(tickets) and
        set(tickets) == {f"FS-{n:03}" for n in range(1, 19)}, "ticket list")
links = 0
for doc in docs:
    body = doc.read_text(encoding="utf-8")
    require(body.count(chr(96)*3) % 2 == 0, f"unclosed fence {doc}")
    for ticket in re.findall(r"FS-\d{3}", body):
        require(ticket in tickets or ticket == "FS-000", ticket)
    for url in re.findall(r"\]\(([^)]+)\)", body):
        if url.startswith("https://"):
            continue
        dest = (doc.parent / url).resolve()
        require(ROOT in dest.parents and dest.exists(), f"{doc}: {url}")
        links += 1
print(f"OK: {len(docs)} Markdown files, {links} local links, {len(tickets)} tickets, "
      f"{len(cases)} examples, {len(invalid)} negative checks")
