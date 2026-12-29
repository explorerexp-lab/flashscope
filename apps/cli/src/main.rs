use flashscope_core::summary::{Finding, State, Summary, Verdict};
use flashscope_fixtures::{CASES, load};
use std::{env, process::ExitCode};

fn usage() -> String {
    let names = CASES
        .iter()
        .map(|(name, _)| *name)
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "Usage: flashscope-cli --version | --help | demo <case> [--json]\nSimulation cases: {names}"
    )
}

fn status(report: &Summary) -> u8 {
    match report.verdict() {
        Verdict::Unsafe | Verdict::Attention => 5,
        Verdict::Incomplete if report.evidence().state == State::Refused => 3,
        Verdict::Incomplete => 4,
        Verdict::Unknown | Verdict::PassedScope => 0,
    }
}

fn render_json(report: &Summary) -> String {
    let e = report.evidence();
    serde_json::json!({
        "schema_version": 1,
        "source": e.source.as_str(),
        "operation": e.operation.as_str(),
        "state": e.state.as_str(),
        "reported_bytes": e.reported_bytes.map(|n| n.to_string()),
        "planned_bytes": e.planned_bytes.map(|n| n.to_string()),
        "verified_bytes": e.verified_bytes.to_string(),
        "mismatch_bytes": e.mismatch_bytes.to_string(),
        "findings": e.findings.iter().map(|f| f.as_str()).collect::<Vec<_>>(),
        "verdict": report.verdict().as_str(),
    })
    .to_string()
}

fn render_text(report: &Summary) -> String {
    let e = report.evidence();
    let conclusion = match report.verdict() {
        Verdict::Unknown => "Health unknown. Inspection alone cannot verify stored data.",
        Verdict::PassedScope => "The tested payload matched. Remaining capacity is unverified.",
        Verdict::Unsafe if e.findings.contains(&Finding::AddressAlias) => {
            "Address aliasing detected. Do not rely on this copy."
        }
        Verdict::Unsafe => {
            "Data mismatch detected. Preserve independent copies and avoid further writes."
        }
        Verdict::Attention => "Read error. Preserve accessible data before further testing.",
        Verdict::Incomplete if e.state == State::Refused => {
            "Test refused. No verification took place."
        }
        Verdict::Incomplete if e.findings.contains(&Finding::MissingPayload) => {
            "Test data missing. Verification is incomplete."
        }
        Verdict::Incomplete => "Verification interrupted. Only matched bytes are confirmed.",
    };
    let findings = e
        .findings
        .iter()
        .map(|f| f.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    let count = |n: Option<u64>| n.map_or_else(|| "n/a".to_owned(), |v| v.to_string());
    format!(
        "SIMULATION · {}\n{conclusion}\n\nOperation: {} ({})\nReported bytes: {}\nPlanned bytes: {}\nVerified bytes: {}\nMismatched bytes: {}\nFindings: {}\n\nSynthetic data only. No physical drive was tested.",
        report.verdict().as_str(),
        e.operation.as_str(),
        e.state.as_str(),
        count(e.reported_bytes),
        count(e.planned_bytes),
        e.verified_bytes,
        e.mismatch_bytes,
        if findings.is_empty() {
            "none"
        } else {
            &findings
        }
    )
}

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let (command, name, flag) = (args.next(), args.next(), args.next());
    match (
        command.as_deref().and_then(|s| s.to_str()),
        name.as_deref(),
        flag.as_deref(),
    ) {
        (Some("--version"), None, None) => println!("flashscope-cli {}", flashscope_core::VERSION),
        (Some("--help"), None, None) => println!("{}", usage()),
        (Some("demo"), Some(name), flag)
            if flag.is_none_or(|f| f == "--json") && args.next().is_none() =>
        {
            let Some(report) = name.to_str().and_then(|s| load(s).ok()) else {
                eprintln!("Unknown or invalid simulation case.\n{}", usage());
                return ExitCode::from(2);
            };
            println!(
                "{}",
                if flag.is_some() {
                    render_json(&report)
                } else {
                    render_text(&report)
                }
            );
            return ExitCode::from(status(&report));
        }
        _ => {
            eprintln!("{}", usage());
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
