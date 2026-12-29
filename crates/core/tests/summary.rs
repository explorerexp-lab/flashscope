use flashscope_core::summary::*;

fn full() -> Evidence {
    Evidence {
        source: Source::Fixture,
        operation: Operation::Verify,
        state: State::Completed,
        reported_bytes: None,
        planned_bytes: Some(4),
        verified_bytes: 4,
        mismatch_bytes: 0,
        findings: vec![],
    }
}

#[test]
fn canonical_decimal_only() {
    assert_eq!(parse_count("0"), Ok(0));
    assert_eq!(parse_count("18446744073709551615"), Ok(u64::MAX));
    for bad in [
        "",
        "00",
        "+1",
        "-1",
        "1 ",
        "４",
        "1e0",
        "18446744073709551616",
    ] {
        assert_eq!(parse_count(bad), Err(Error::InvalidCount));
    }
}

#[test]
fn wire_tokens_are_exact() {
    assert_eq!(
        "address_alias".parse::<Finding>().unwrap().as_str(),
        "address_alias"
    );
    assert!("passed".parse::<Verdict>().is_err());
    assert!("Completed".parse::<State>().is_err());
}

#[test]
fn checked_totals_and_limits() {
    let max = Evidence {
        planned_bytes: Some(u64::MAX),
        verified_bytes: u64::MAX,
        ..full()
    };
    assert_eq!(
        max.clone().evaluate().unwrap().verdict(),
        Verdict::PassedScope
    );
    let overflow = Evidence {
        mismatch_bytes: 1,
        findings: vec![Finding::DataMismatch],
        ..max
    };
    assert_eq!(overflow.evaluate().unwrap_err(), Error::CoverageOverflow);
    for plan in [None, Some(0), Some(5)] {
        let evidence = Evidence {
            planned_bytes: plan,
            reported_bytes: Some(4),
            ..full()
        };
        assert_eq!(evidence.evaluate().unwrap_err(), Error::InvalidPlan);
    }
    assert_eq!(
        Evidence {
            verified_bytes: 5,
            ..full()
        }
        .evaluate()
        .unwrap_err(),
        Error::ExceedsPlan
    );
}

#[test]
fn cannot_import_false_pass() {
    let e = Evidence {
        verified_bytes: 3,
        findings: vec![Finding::MissingPayload],
        ..full()
    };
    assert_eq!(
        Summary::import(e, Verdict::PassedScope).unwrap_err(),
        Error::VerdictConflict {
            computed: Verdict::Incomplete
        }
    );
}

#[test]
fn contradictory_findings_are_invalid() {
    for findings in [
        vec![Finding::MissingPayload],
        vec![Finding::TelemetryUnavailable],
        vec![Finding::DataMismatch],
    ] {
        assert_eq!(
            Evidence { findings, ..full() }.evaluate().unwrap_err(),
            Error::InvalidFinding
        );
    }
    let duplicate = Evidence {
        findings: vec![Finding::ReadError; 2],
        ..full()
    };
    assert_eq!(duplicate.evaluate().unwrap_err(), Error::DuplicateFinding);
    let missing_code = Evidence {
        verified_bytes: 3,
        mismatch_bytes: 1,
        ..full()
    };
    assert_eq!(missing_code.evaluate().unwrap_err(), Error::InvalidFinding);
}

#[test]
fn damage_survives_early_stop() {
    for state in [State::Interrupted, State::Failed, State::Cancelled] {
        let e = Evidence {
            state,
            verified_bytes: 2,
            ..full()
        };
        assert_eq!(e.clone().evaluate().unwrap().verdict(), Verdict::Incomplete);
        let read = Evidence {
            findings: vec![Finding::ReadError],
            ..e
        };
        assert_eq!(
            read.clone().evaluate().unwrap().verdict(),
            Verdict::Attention
        );
        for (code, count) in [(Finding::AddressAlias, 0), (Finding::DataMismatch, 1)] {
            let damage = Evidence {
                mismatch_bytes: count,
                findings: vec![Finding::ReadError, code],
                ..read.clone()
            };
            assert_eq!(damage.evaluate().unwrap().verdict(), Verdict::Unsafe);
        }
    }
}

#[test]
fn inspection_and_refusal_never_pass() {
    let refused = Evidence {
        state: State::Refused,
        ..full()
    };
    assert_eq!(
        refused.clone().evaluate().unwrap_err(),
        Error::RefusedWithEvidence
    );
    let empty = Evidence {
        verified_bytes: 0,
        ..refused
    };
    assert_eq!(
        empty.clone().evaluate().unwrap().verdict(),
        Verdict::Incomplete
    );
    let inspection = Evidence {
        operation: Operation::Inspect,
        state: State::Completed,
        planned_bytes: None,
        findings: vec![Finding::TelemetryUnavailable],
        ..empty
    };
    assert_eq!(inspection.evaluate().unwrap().verdict(), Verdict::Unknown);
}
