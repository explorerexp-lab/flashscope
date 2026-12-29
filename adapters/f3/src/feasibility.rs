//! Bounded-plan feasibility and safety evaluation for F3 (`f3write` / `f3read`).

/// Safety guarantees that F3 can or cannot enforce as a subprocess.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct F3SafetyAssessment {
    pub operation_supported: bool,
    pub granularity_bytes: u64,
    pub can_pin_directory_fd: bool,
    pub requires_preallocated_private_subdir: bool,
    pub unsupported_reasons: Vec<&'static str>,
}

/// Evaluate whether an F3 S2 plan can satisfy FlashScope's safety policy on a given platform.
pub fn assess_f3_plan_feasibility(
    platform_os: &str,
    free_bytes: u64,
    reserve_bytes: u64,
    planned_bytes: u64,
) -> F3SafetyAssessment {
    let mut reasons = Vec::new();
    const ONE_GIB: u64 = 1024 * 1024 * 1024;

    if platform_os.eq_ignore_ascii_case("windows") {
        reasons.push("no_reviewed_upstream_windows_f3_build");
    }
    if planned_bytes == 0 || !planned_bytes.is_multiple_of(ONE_GIB) {
        reasons.push("f3_requires_1gib_file_granularity");
    }
    if free_bytes.saturating_sub(reserve_bytes) < planned_bytes {
        reasons.push("insufficient_free_space_after_reserve");
    }
    // F3 accepts a filesystem path string rather than an open directory FD,
    // creating a TOCTOU window if the mount disappears or is replaced mid-run.
    reasons.push("subprocess_path_binding_toctou_unmitigated");

    F3SafetyAssessment {
        operation_supported: false,
        granularity_bytes: ONE_GIB,
        can_pin_directory_fd: false,
        requires_preallocated_private_subdir: true,
        unsupported_reasons: reasons,
    }
}
