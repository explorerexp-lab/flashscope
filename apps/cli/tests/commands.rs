use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_flashscope-cli"))
        .args(args)
        .output()
        .expect("could not start the compiled CLI")
}

#[test]
fn version_matches_package() {
    let out = run(&["--version"]);
    assert!(out.status.success());
    assert_eq!(
        out.stdout,
        concat!("flashscope-cli ", env!("CARGO_PKG_VERSION"), "\n").as_bytes()
    );
    assert!(out.stderr.is_empty());
}

#[test]
fn help_uses_stdout() {
    let out = run(&["--help"]);
    assert!(out.status.success());
    assert!(out.stdout.starts_with(b"Usage: flashscope-cli"));
    assert!(out.stderr.is_empty());
}

#[test]
fn unsupported_invocations_return_usage_only() {
    let help = run(&["--help"]);
    for args in [
        &[][..],
        &["scan"],
        &["--version", "extra"],
        &["--help", "extra"],
    ] {
        let out = run(args);
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
        assert_eq!(out.stderr, help.stdout);
    }
}

#[test]
fn every_demo_matches_its_fixture_in_both_formats() {
    let cases = [
        ("alias", 5, "Address aliasing"),
        ("blocked", 3, "Test refused"),
        ("corruption", 5, "Data mismatch"),
        ("missing", 4, "Test data missing"),
        ("partial", 4, "Verification interrupted"),
        ("read-error", 5, "Read error"),
        ("unknown", 0, "Health unknown"),
        ("verified", 0, "tested payload matched"),
    ];
    assert_eq!(cases.len(), flashscope_fixtures::CASES.len());
    for (name, code, message) in cases {
        let raw = flashscope_fixtures::CASES
            .iter()
            .find(|(key, _)| *key == name)
            .unwrap()
            .1;
        let expected: serde_json::Value = serde_json::from_str(raw).unwrap();
        let json = run(&["demo", name, "--json"]);
        assert_eq!(json.status.code(), Some(code), "{name}");
        assert!(json.stderr.is_empty());
        assert_eq!(json.stdout.iter().filter(|&&b| b == b'\n').count(), 1);
        assert!(json.stdout.ends_with(b"\n"));
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&json.stdout).unwrap(),
            expected
        );
        let text = run(&["demo", name]);
        assert_eq!(text.status.code(), Some(code), "{name}");
        assert!(text.stderr.is_empty());
        let body = String::from_utf8(text.stdout).unwrap();
        assert!(body.starts_with("SIMULATION"));
        assert!(body.contains(message));
        assert!(body.contains(expected["verdict"].as_str().unwrap()));
        assert!(body.contains("No physical drive was tested."));
        for (field, label) in [
            ("reported_bytes", "Reported"),
            ("planned_bytes", "Planned"),
            ("verified_bytes", "Verified"),
            ("mismatch_bytes", "Mismatched"),
        ] {
            let value = expected[field].as_str().unwrap_or("n/a");
            assert!(
                body.lines()
                    .any(|line| line == format!("{label} bytes: {value}"))
            );
        }
        for code in expected["findings"].as_array().unwrap() {
            assert!(body.contains(code.as_str().unwrap()));
        }
    }
}

#[test]
fn invalid_demo_arguments_never_emit_a_report() {
    for args in [
        &["demo"][..],
        &["demo", "--json"],
        &["demo", "verifie"],
        &["demo", "../fixtures/verified.json", "--json"],
        &["demo", "verified", "--extra"],
        &["demo", "verified", "--json", "extra"],
        &["demo", "unknown", "--json", "--json"],
    ] {
        let out = run(args);
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
        assert!(!out.stderr.is_empty());
    }
}
