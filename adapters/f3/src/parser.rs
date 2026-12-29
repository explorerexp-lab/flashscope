//! Pure parsers for representative `f3write` and `f3read` text output.

use crate::types::{F3ByteMeasure, F3Outcome, F3ReadReport, F3WriteReport};

/// Errors returned on malformed, unexpected, or unsupported-locale F3 output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum F3ParseError {
    EmptyOutput,
    UnsupportedLocale(String),
    UnexpectedFormat(String),
    InvalidUnit(String),
    ArithmeticOverflow,
}

/// Parse an F3 size string like `1.00 GB`, `512.00 KB`, `0.00 Byte` (1024-based in F3)
/// or `(1024 sectors)` into bytes using checked integer arithmetic.
pub fn parse_f3_size_to_bytes(raw: &str) -> Result<u64, F3ParseError> {
    let trimmed = raw.trim();
    let mut parts = trimmed.split_whitespace();
    let num_s = parts
        .next()
        .ok_or_else(|| F3ParseError::UnexpectedFormat(raw.to_string()))?;
    let unit_s = parts
        .next()
        .ok_or_else(|| F3ParseError::InvalidUnit(raw.to_string()))?;

    let multiplier: u128 = match unit_s {
        "Byte" | "Bytes" | "B" => 1,
        "KB" | "KiB" => 1024,
        "MB" | "MiB" => 1024 * 1024,
        "GB" | "GiB" => 1024 * 1024 * 1024,
        "TB" | "TiB" => 1024 * 1024 * 1024 * 1024,
        _ => return Err(F3ParseError::InvalidUnit(raw.to_string())),
    };

    // Parse fixed-point decimal (up to 2 fractional digits) without f64 precision loss.
    let (int_part, frac_part) = match num_s.split_once('.') {
        Some((i, f)) => (i, f),
        None => (num_s, ""),
    };
    if int_part.is_empty()
        || !int_part.bytes().all(|b| b.is_ascii_digit())
        || !frac_part.bytes().all(|b| b.is_ascii_digit())
        || frac_part.len() > 6
    {
        return Err(F3ParseError::UnexpectedFormat(raw.to_string()));
    }
    let whole = int_part
        .parse::<u128>()
        .map_err(|_| F3ParseError::ArithmeticOverflow)?;
    let scale = 10u128.pow(frac_part.len() as u32);
    let frac = if frac_part.is_empty() {
        0u128
    } else {
        frac_part
            .parse::<u128>()
            .map_err(|_| F3ParseError::ArithmeticOverflow)?
    };
    let whole_bytes = whole
        .checked_mul(multiplier)
        .ok_or(F3ParseError::ArithmeticOverflow)?;
    let frac_bytes = frac
        .checked_mul(multiplier)
        .ok_or(F3ParseError::ArithmeticOverflow)?
        / scale;
    let total = whole_bytes
        .checked_add(frac_bytes)
        .ok_or(F3ParseError::ArithmeticOverflow)?;
    u64::try_from(total).map_err(|_| F3ParseError::ArithmeticOverflow)
}

fn check_locale_and_version(text: &str) -> Result<Option<String>, F3ParseError> {
    let lower = text.to_ascii_lowercase();
    if lower.contains("speicherplatz") || lower.contains("daten") || lower.contains("erreur") {
        return Err(F3ParseError::UnsupportedLocale(
            "non-English F3 output detected".to_string(),
        ));
    }
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with("F3 write ") || t.starts_with("F3 read ") {
            return Ok(Some(t.to_string()));
        }
    }
    Ok(None)
}

fn parse_measure_line(line: &str) -> Result<F3ByteMeasure, F3ParseError> {
    let (_, rhs) = line
        .split_once(':')
        .ok_or_else(|| F3ParseError::UnexpectedFormat(line.to_string()))?;
    let rhs = rhs.trim();
    let (size_part, sectors) = if let Some((sz, sec_rest)) = rhs.split_once('(') {
        let sec_num = sec_rest
            .split_whitespace()
            .next()
            .and_then(|s| s.parse::<u64>().ok());
        (sz.trim(), sec_num)
    } else {
        (rhs, None)
    };
    // Prefer exact sector count * 512 when sectors are explicitly reported by F3.
    let bytes = match sectors {
        Some(s) => s.checked_mul(512).ok_or(F3ParseError::ArithmeticOverflow)?,
        None => parse_f3_size_to_bytes(size_part)?,
    };
    Ok(F3ByteMeasure {
        bytes,
        sectors,
        raw_text: rhs.to_string(),
    })
}

/// Parse representative `f3write` stdout/stderr output.
pub fn parse_f3write_output(
    text: &str,
    files_expected: Option<u64>,
    exit_code: i32,
) -> Result<F3WriteReport, F3ParseError> {
    if text.trim().is_empty() {
        return Err(F3ParseError::EmptyOutput);
    }
    let engine_version = check_locale_and_version(text)?;
    let mut files_created = Vec::new();
    let mut free_space_bytes = None;
    let mut average_speed_bytes_per_sec = None;
    let mut write_errors = 0u64;
    let mut interrupted = false;
    let mut saw_free_space = false;

    for line in text.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("Free space:") {
            free_space_bytes = Some(parse_f3_size_to_bytes(rest)?);
            saw_free_space = true;
        } else if t.starts_with("Creating file ") && t.ends_with("OK!") {
            let name = t
                .trim_start_matches("Creating file ")
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_string();
            if !name.is_empty() {
                files_created.push(name);
            }
        } else if let Some(rest) = t.strip_prefix("Average writing speed:") {
            let speed_part = rest.trim().trim_end_matches("/s");
            average_speed_bytes_per_sec = Some(parse_f3_size_to_bytes(speed_part)?);
        } else if t.contains("Write error")
            || t.contains("Input/output error")
            || t.contains("No space left")
        {
            write_errors = write_errors.saturating_add(1);
        } else if t.contains("Interrupted") || t.contains("SIGINT") {
            interrupted = true;
        }
    }

    if !saw_free_space && files_created.is_empty() && write_errors == 0 && !interrupted {
        return Err(F3ParseError::UnexpectedFormat(
            "no recognisable f3write markers".to_string(),
        ));
    }

    let bytes_written = (files_created.len() as u64)
        .checked_mul(1024 * 1024 * 1024)
        .ok_or(F3ParseError::ArithmeticOverflow)?;
    let incomplete = interrupted
        || exit_code != 0
        || write_errors > 0
        || average_speed_bytes_per_sec.is_none()
        || files_expected.is_some_and(|exp| (files_created.len() as u64) < exp);

    Ok(F3WriteReport {
        engine_version,
        files_expected,
        files_created,
        free_space_bytes,
        bytes_written,
        average_speed_bytes_per_sec,
        write_errors,
        interrupted,
        incomplete,
        exit_code,
    })
}

/// Parse representative `f3read` stdout/stderr output.
pub fn parse_f3read_output(
    text: &str,
    files_expected: Option<u64>,
    expected_files_list: &[&str],
    exit_code: i32,
) -> Result<F3ReadReport, F3ParseError> {
    if text.trim().is_empty() {
        return Err(F3ParseError::EmptyOutput);
    }
    let engine_version = check_locale_and_version(text)?;
    let zero = || F3ByteMeasure {
        bytes: 0,
        sectors: Some(0),
        raw_text: "0.00 Byte (0 sectors)".to_string(),
    };

    let mut data_ok = zero();
    let mut data_lost = zero();
    let mut corrupted = zero();
    let mut slightly_changed = zero();
    let mut overwritten = zero();
    let mut seen_ok = false;
    let mut seen_lost = false;
    let mut seen_sections = 0u32;
    let mut files_processed = Vec::new();
    let mut read_errors = 0u64;
    let mut average_speed_bytes_per_sec = None;
    let mut interrupted = false;

    for line in text.lines() {
        let t = line.trim();
        if t.starts_with("Validating file ") {
            let name = t
                .trim_start_matches("Validating file ")
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_string();
            if !name.is_empty() {
                files_processed.push(name);
            }
        } else if t.starts_with("Data OK:") {
            data_ok = parse_measure_line(t)?;
            seen_ok = true;
            seen_sections += 1;
        } else if t.starts_with("Data LOST:") {
            data_lost = parse_measure_line(t)?;
            seen_lost = true;
            seen_sections += 1;
        } else if t.starts_with("Corrupted:") {
            corrupted = parse_measure_line(t)?;
            seen_sections += 1;
        } else if t.starts_with("Slightly changed:") {
            slightly_changed = parse_measure_line(t)?;
            seen_sections += 1;
        } else if t.starts_with("Overwritten:") {
            overwritten = parse_measure_line(t)?;
            seen_sections += 1;
        } else if let Some(rest) = t.strip_prefix("Average reading speed:") {
            let speed_part = rest.trim().trim_end_matches("/s");
            average_speed_bytes_per_sec = Some(parse_f3_size_to_bytes(speed_part)?);
        } else if t.contains("Read error") || t.contains("Input/output error") {
            read_errors = read_errors.saturating_add(1);
        } else if t.contains("Interrupted") || t.contains("SIGINT") {
            interrupted = true;
        }
    }

    if seen_sections == 0 && files_processed.is_empty() && read_errors == 0 && !interrupted {
        return Err(F3ParseError::UnexpectedFormat(
            "no recognisable f3read markers".to_string(),
        ));
    }

    let missing_files: Vec<String> = expected_files_list
        .iter()
        .filter(|&&f| !files_processed.iter().any(|p| p == f))
        .map(|s| (*s).to_string())
        .collect();

    let incomplete = !seen_ok
        || !seen_lost
        || interrupted
        || exit_code != 0
        || !missing_files.is_empty()
        || files_expected.is_some_and(|exp| (files_processed.len() as u64) < exp);

    let outcome = if overwritten.bytes > 0 {
        F3Outcome::CapacityMismatch
    } else if corrupted.bytes > 0 || slightly_changed.bytes > 0 {
        F3Outcome::HardwareCorruption
    } else if !missing_files.is_empty() || data_lost.bytes > 0 {
        F3Outcome::MissingPayload
    } else if !seen_ok || !seen_lost {
        F3Outcome::InsufficientEvidence
    } else if incomplete || read_errors > 0 {
        F3Outcome::IncompleteCoverage
    } else {
        F3Outcome::VerifiedScope
    };

    Ok(F3ReadReport {
        engine_version,
        files_expected,
        files_processed: files_processed.len() as u64,
        data_ok,
        data_lost,
        corrupted,
        slightly_changed,
        overwritten,
        missing_files,
        read_errors,
        average_speed_bytes_per_sec,
        interrupted,
        incomplete,
        exit_code,
        outcome,
    })
}
