use flashscope_core::summary::{Source, Verdict::*};
use flashscope_fixtures::{CASES, Error, decode, load};
use std::process::Command;

#[test]
fn all_embedded_cases_match() {
    let expected = [
        ("alias", Unsafe),
        ("blocked", Incomplete),
        ("corruption", Unsafe),
        ("missing", Incomplete),
        ("partial", Incomplete),
        ("read-error", Attention),
        ("unknown", Unknown),
        ("verified", PassedScope),
    ];
    assert_eq!(CASES.len(), expected.len());
    for (name, verdict) in expected {
        let result = load(name).unwrap();
        assert_eq!(result.verdict(), verdict);
        assert_eq!(result.evidence().source, Source::Fixture);
    }
}

#[test]
fn identifiers_are_not_paths() {
    for name in [
        "",
        "UNKNOWN",
        "unknown.json",
        "../unknown",
        "/tmp/verified",
        "https://example.org",
        "verified\0",
        " verified",
    ] {
        assert_eq!(load(name).unwrap_err(), Error::UnknownCase);
    }
}

const SAMPLE: &str = r#"{"schema_version":1,"source":"fixture","operation":"inspect","state":"completed","reported_bytes":null,"planned_bytes":null,"verified_bytes":"0","mismatch_bytes":"0","findings":[],"verdict":"unknown"}"#;

#[test]
fn strict_object_shape() {
    assert_eq!(decode(SAMPLE).unwrap().verdict(), Unknown);
    for extra in [
        r#""extra":0,"#,
        r#""source":"fixture","#,
        r#""sour\u0063e":"observed","#,
    ] {
        assert_eq!(
            decode(&format!("{{{extra}{}", &SAMPLE[1..])).unwrap_err(),
            Error::InvalidJson
        );
    }
    for key in ["reported_bytes", "planned_bytes"] {
        let missing = SAMPLE.replace(&format!(r#""{key}":null,"#), "");
        assert_eq!(decode(&missing).unwrap_err(), Error::InvalidJson);
    }
    for n in 0..SAMPLE.len() {
        assert!(decode(&SAMPLE[..n]).is_err());
    }
    assert!(decode(&format!("{SAMPLE}{SAMPLE}")).is_err());
    assert!(
        decode(r#"[1,"fixture","inspect","completed",null,null,"0","0",[],"unknown"]"#).is_err()
    );
}

#[test]
fn rejects_substitutions() {
    assert_eq!(
        decode(&SAMPLE.replace("fixture", "observed")).unwrap_err(),
        Error::WrongSource
    );
    assert_eq!(
        decode(&SAMPLE.replace('1', "2")).unwrap_err(),
        Error::UnsupportedVersion
    );
    for version in ["true", "1.0", r#""1""#] {
        assert!(decode(&SAMPLE.replace('1', version)).is_err());
    }
    assert!(decode(&SAMPLE.replace("unknown", "passed_scope")).is_err());
    assert!(decode(&SAMPLE.replace(r#""0""#, r#""00""#)).is_err());
}

#[test]
fn replay_python_oracle() {
    // Only the test envelope goes through Value. Raw duplicate keys are tested separately.
    let python = if cfg!(windows) { "python" } else { "python3" };
    let output = Command::new(python)
        .args(["../../scripts/summary_oracle.py", "--jsonl"])
        .output()
        .expect("Python 3 is required for oracle replay");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let mut totals = [0usize; 2];
    for line in std::str::from_utf8(&output.stdout).unwrap().lines() {
        let row: serde_json::Value = serde_json::from_str(line).unwrap();
        let expected = row["accept"].as_bool().unwrap();
        let actual = decode(&row["summary"].to_string());
        assert_eq!(actual.is_ok(), expected, "{}: {actual:?}", row["id"]);
        totals[usize::from(expected)] += 1;
    }
    assert_eq!(totals, [615, 55]);
}
