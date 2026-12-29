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
