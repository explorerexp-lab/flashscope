//! Deterministic offline tests for `flashscope-adapter-f3` (`FS-011`).
//! Never executes `f3write`, `f3read`, `f3probe`, `f3fix`, or `f3brew`.

use flashscope_adapter_f3::{
    F3Outcome, F3ParseError, assess_f3_plan_feasibility, parse_f3_size_to_bytes,
    parse_f3read_output, parse_f3write_output,
};

const F3WRITE_OK: &str = "\
F3 write 8.0
Copyright (C) 2010 Digirati Internet LTDA.
This is free software; see the source for copying conditions.

Free space: 4.00 GB
Creating file 1.h2w ... OK!
Creating file 2.h2w ... OK!
Free space: 2.00 GB
Average writing speed: 25.50 MB/s
";

const F3READ_OK: &str = "\
F3 read 8.0
Copyright (C) 2010 Digirati Internet LTDA.
This is free software; see the source for copying conditions.

                  SECTORS      ok/corrupted/changed/overwritten
Validating file 1.h2w ... 2097152/        0/      0/      0
Validating file 2.h2w ... 2097152/        0/      0/      0

  Data OK: 2.00 GB (4194304 sectors)
Data LOST: 0.00 Byte (0 sectors)
\t       Corrupted: 0.00 Byte (0 sectors)
\tSlightly changed: 0.00 Byte (0 sectors)
\t     Overwritten: 0.00 Byte (0 sectors)
Average reading speed: 40.00 MB/s
";

#[test]
fn t01_f3write_happy_path() {
    let r = parse_f3write_output(F3WRITE_OK, Some(2), 0).unwrap();
    assert_eq!(r.engine_version.as_deref(), Some("F3 write 8.0"));
    assert_eq!(r.files_created, vec!["1.h2w", "2.h2w"]);
    assert_eq!(r.bytes_written, 2 * 1024 * 1024 * 1024);
    assert!(!r.incomplete);
    assert!(r.average_speed_bytes_per_sec.is_some());
}

#[test]
fn t02_f3read_happy_path() {
    let r = parse_f3read_output(F3READ_OK, Some(2), &["1.h2w", "2.h2w"], 0).unwrap();
    assert_eq!(r.outcome, F3Outcome::VerifiedScope);
    assert_eq!(r.files_processed, 2);
    assert_eq!(r.data_ok.bytes, 4_194_304 * 512);
    assert!(!r.incomplete);
}

#[test]
fn t03_zero_exit_code_does_not_override_overwritten_alias() {
    let out = F3READ_OK.replace(
        "Overwritten: 0.00 Byte (0 sectors)",
        "Overwritten: 1.00 GB (2097152 sectors)",
    );
    let r = parse_f3read_output(&out, Some(2), &["1.h2w", "2.h2w"], 0).unwrap();
    assert_eq!(r.outcome, F3Outcome::CapacityMismatch);
    assert_eq!(r.overwritten.bytes, 2_097_152 * 512);
}

#[test]
fn t04_corrupted_sectors_classified_hardware_corruption() {
    let out = F3READ_OK.replace(
        "Corrupted: 0.00 Byte (0 sectors)",
        "Corrupted: 4.00 KB (8 sectors)",
    );
    let r = parse_f3read_output(&out, Some(2), &["1.h2w", "2.h2w"], 0).unwrap();
    assert_eq!(r.outcome, F3Outcome::HardwareCorruption);
    assert_eq!(r.corrupted.bytes, 4096);
}

#[test]
fn t05_slightly_changed_sectors_classified_hardware_corruption() {
    let out = F3READ_OK.replace(
        "Slightly changed: 0.00 Byte (0 sectors)",
        "Slightly changed: 512.00 Byte (1 sectors)",
    );
    let r = parse_f3read_output(&out, Some(2), &["1.h2w", "2.h2w"], 0).unwrap();
    assert_eq!(r.outcome, F3Outcome::HardwareCorruption);
    assert_eq!(r.slightly_changed.bytes, 512);
}

#[test]
fn t06_data_lost_classified_missing_payload() {
    let out = F3READ_OK.replace(
        "Data LOST: 0.00 Byte (0 sectors)",
        "Data LOST: 1.00 MB (2048 sectors)",
    );
    let r = parse_f3read_output(&out, Some(2), &["1.h2w", "2.h2w"], 0).unwrap();
    assert_eq!(r.outcome, F3Outcome::MissingPayload);
}

#[test]
fn t07_missing_expected_file_classified_missing_payload() {
    let r = parse_f3read_output(F3READ_OK, Some(3), &["1.h2w", "2.h2w", "3.h2w"], 0).unwrap();
    assert_eq!(r.outcome, F3Outcome::MissingPayload);
    assert_eq!(r.missing_files, vec!["3.h2w"]);
    assert!(r.incomplete);
}

#[test]
fn t08_zero_exit_with_truncated_summary_is_insufficient_or_incomplete() {
    let truncated = "F3 read 8.0\nValidating file 1.h2w ... 2097152/0/0/0\n";
    let r = parse_f3read_output(truncated, Some(1), &["1.h2w"], 0).unwrap();
    assert_eq!(r.outcome, F3Outcome::InsufficientEvidence);
    assert!(r.incomplete);
}

#[test]
fn t09_nonzero_exit_with_complete_zero_error_summary_is_incomplete_coverage() {
    let r = parse_f3read_output(F3READ_OK, Some(2), &["1.h2w", "2.h2w"], 1).unwrap();
    assert_eq!(r.outcome, F3Outcome::IncompleteCoverage);
    assert!(r.incomplete);
}

#[test]
fn t10_read_error_line_forces_incomplete_coverage() {
    let out = format!("{F3READ_OK}Read error on file 2.h2w: Input/output error\n");
    let r = parse_f3read_output(&out, Some(2), &["1.h2w", "2.h2w"], 0).unwrap();
    assert_eq!(r.read_errors, 1);
    assert_eq!(r.outcome, F3Outcome::IncompleteCoverage);
}

#[test]
fn t11_interrupted_f3read_classified_incomplete() {
    let out = format!("{F3READ_OK}Interrupted by SIGINT\n");
    let r = parse_f3read_output(&out, Some(2), &["1.h2w", "2.h2w"], 130).unwrap();
    assert!(r.interrupted);
    assert_eq!(r.outcome, F3Outcome::IncompleteCoverage);
}

#[test]
fn t12_f3write_write_error_marks_incomplete() {
    let out = "F3 write 8.0\nFree space: 2.00 GB\nCreating file 1.h2w ... Write error: No space left on device\n";
    let r = parse_f3write_output(out, Some(2), 1).unwrap();
    assert_eq!(r.write_errors, 1);
    assert!(r.incomplete);
}

#[test]
fn t13_f3write_interrupted_marks_incomplete() {
    let out = "F3 write 8.0\nFree space: 2.00 GB\nCreating file 1.h2w ... OK!\nInterrupted\n";
    let r = parse_f3write_output(out, Some(2), 130).unwrap();
    assert!(r.interrupted);
    assert!(r.incomplete);
}

#[test]
fn t14_f3write_fewer_files_than_expected_marks_incomplete() {
    let r = parse_f3write_output(F3WRITE_OK, Some(4), 0).unwrap();
    assert!(r.incomplete);
}

#[test]
fn t15_empty_output_rejected() {
    assert_eq!(
        parse_f3write_output("   ", None, 0),
        Err(F3ParseError::EmptyOutput)
    );
    assert_eq!(
        parse_f3read_output("", None, &[], 0),
        Err(F3ParseError::EmptyOutput)
    );
}

#[test]
fn t16_unsupported_locale_rejected() {
    assert!(matches!(
        parse_f3write_output("Freier Speicherplatz: 4.00 GB", None, 0),
        Err(F3ParseError::UnsupportedLocale(_))
    ));
}

#[test]
fn t17_unexpected_format_rejected() {
    assert!(matches!(
        parse_f3read_output("completely unrelated text\n", None, &[], 0),
        Err(F3ParseError::UnexpectedFormat(_))
    ));
}

#[test]
fn t18_unit_conversions_checked() {
    assert_eq!(parse_f3_size_to_bytes("0.00 Byte"), Ok(0));
    assert_eq!(parse_f3_size_to_bytes("1.00 KB"), Ok(1024));
    assert_eq!(
        parse_f3_size_to_bytes("2.50 MB"),
        Ok(2 * 1024 * 1024 + 512 * 1024)
    );
    assert_eq!(parse_f3_size_to_bytes("1.00 GB"), Ok(1024 * 1024 * 1024));
    assert_eq!(parse_f3_size_to_bytes("1.00 TB"), Ok(1024u64.pow(4)));
}

#[test]
fn t19_invalid_unit_rejected() {
    assert!(matches!(
        parse_f3_size_to_bytes("10.00 XB"),
        Err(F3ParseError::InvalidUnit(_))
    ));
}

#[test]
fn t20_size_overflow_rejected() {
    assert_eq!(
        parse_f3_size_to_bytes("99999999999999999 TB"),
        Err(F3ParseError::ArithmeticOverflow)
    );
}

#[test]
fn t21_feasibility_flags_windows_lack_of_reviewed_build() {
    let a = assess_f3_plan_feasibility(
        "windows",
        10 * 1024 * 1024 * 1024,
        1024 * 1024 * 1024,
        2 * 1024 * 1024 * 1024,
    );
    assert!(!a.operation_supported);
    assert!(
        a.unsupported_reasons
            .contains(&"no_reviewed_upstream_windows_f3_build")
    );
}

#[test]
fn t22_feasibility_flags_non_1gib_granularity() {
    let a = assess_f3_plan_feasibility(
        "linux",
        10 * 1024 * 1024 * 1024,
        256 * 1024 * 1024,
        512 * 1024 * 1024,
    );
    assert!(!a.operation_supported);
    assert!(
        a.unsupported_reasons
            .contains(&"f3_requires_1gib_file_granularity")
    );
}

#[test]
fn t23_feasibility_flags_insufficient_space_after_reserve() {
    let a = assess_f3_plan_feasibility(
        "linux",
        2 * 1024 * 1024 * 1024,
        256 * 1024 * 1024,
        2 * 1024 * 1024 * 1024,
    );
    assert!(!a.operation_supported);
    assert!(
        a.unsupported_reasons
            .contains(&"insufficient_free_space_after_reserve")
    );
}

#[test]
fn t24_feasibility_flags_path_binding_toctou() {
    let a = assess_f3_plan_feasibility(
        "linux",
        10 * 1024 * 1024 * 1024,
        256 * 1024 * 1024,
        2 * 1024 * 1024 * 1024,
    );
    assert!(!a.can_pin_directory_fd);
    assert!(a.requires_preallocated_private_subdir);
    assert!(
        a.unsupported_reasons
            .contains(&"subprocess_path_binding_toctou_unmitigated")
    );
}

#[test]
fn t25_precedence_alias_beats_corruption_and_missing() {
    let out = F3READ_OK
        .replace(
            "Overwritten: 0.00 Byte (0 sectors)",
            "Overwritten: 1.00 MB (2048 sectors)",
        )
        .replace(
            "Corrupted: 0.00 Byte (0 sectors)",
            "Corrupted: 4.00 KB (8 sectors)",
        )
        .replace(
            "Data LOST: 0.00 Byte (0 sectors)",
            "Data LOST: 4.00 KB (8 sectors)",
        );
    let r = parse_f3read_output(&out, Some(2), &["1.h2w", "2.h2w"], 0).unwrap();
    assert_eq!(r.outcome, F3Outcome::CapacityMismatch);
}

#[test]
fn t26_speed_units_kb_and_gb_supported() {
    let out = F3READ_OK.replace("40.00 MB/s", "950.00 KB/s");
    let r = parse_f3read_output(&out, Some(2), &["1.h2w", "2.h2w"], 0).unwrap();
    assert_eq!(r.average_speed_bytes_per_sec, Some(950 * 1024));
}
