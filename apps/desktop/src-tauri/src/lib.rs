//! Minimal, restricted Tauri 2 bridge for FlashScope (`FS-017`).
//! Simulation-only: no shell execution, no raw device access, no network listeners.

use flashscope_core::summary::{Evidence, Operation, Source, State};
use flashscope_fixtures::decode_summary;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Mutex;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DesktopDeviceDescriptor {
    pub id: String,
    pub name: String,
    pub s2_eligible: bool,
    pub free_bytes: u64,
    pub default_fixture: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DesktopPlanEvaluation {
    pub allowed: bool,
    pub reserve_bytes: u64,
    pub max_plan_bytes: u64,
    pub reasons: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DesktopJobStatus {
    pub job_id: String,
    pub device_id: String,
    pub phase: String,
    pub planned_bytes: u64,
    pub verified_bytes: u64,
    pub mismatch_bytes: u64,
    pub terminal_state: Option<String>,
    pub verdict: Option<String>,
}

#[derive(Default)]
pub struct DesktopSimState {
    jobs: Mutex<BTreeMap<String, DesktopJobStatus>>,
}

fn synthetic_catalog() -> Vec<DesktopDeviceDescriptor> {
    vec![
        DesktopDeviceDescriptor {
            id: "synth-nvme-healthy".to_string(),
            name: "Healthy Internal NVMe SSD (System)".to_string(),
            s2_eligible: false,
            free_bytes: 420_000_000_000,
            default_fixture: "blocked".to_string(),
        },
        DesktopDeviceDescriptor {
            id: "synth-usb3-flash".to_string(),
            name: "USB 3 Flash Drive (64 GB)".to_string(),
            s2_eligible: true,
            free_bytes: 63_900_000_000,
            default_fixture: "verified".to_string(),
        },
    ]
}

#[tauri::command]
pub fn list_synthetic_devices() -> Vec<DesktopDeviceDescriptor> {
    synthetic_catalog()
}

#[tauri::command]
pub fn get_synthetic_device(device_id: String) -> Option<DesktopDeviceDescriptor> {
    synthetic_catalog()
        .into_iter()
        .find(|d| d.id == device_id)
}

#[tauri::command]
pub fn load_fixture_summary(fixture_id: String) -> Result<serde_json::Value, String> {
    let raw = match fixture_id.as_str() {
        "verified" => include_str!("../../../fixtures/verified.json"),
        "corruption" => include_str!("../../../fixtures/corruption.json"),
        "alias" => include_str!("../../../fixtures/alias.json"),
        "partial" => include_str!("../../../fixtures/partial.json"),
        "missing" => include_str!("../../../fixtures/missing.json"),
        "read-error" => include_str!("../../../fixtures/read-error.json"),
        "unknown" => include_str!("../../../fixtures/unknown.json"),
        "blocked" => include_str!("../../../fixtures/blocked.json"),
        _ => return Err("unknown fixture case".to_string()),
    };
    let summary = decode_summary(raw).map_err(|e| format!("{e:?}"))?;
    serde_json::to_value(summary.evidence()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn evaluate_synthetic_plan(
    device_id: String,
    planned_bytes: u64,
    consent_fresh: bool,
) -> DesktopPlanEvaluation {
    let Some(dev) = get_synthetic_device(device_id) else {
        return DesktopPlanEvaluation {
            allowed: false,
            reserve_bytes: 0,
            max_plan_bytes: 0,
            reasons: vec!["unknown_synthetic_device".to_string()],
        };
    };
    let reserve_bytes = (256 * 1024 * 1024).max((dev.free_bytes / 100) * 5);
    let max_plan_bytes = dev.free_bytes.saturating_sub(reserve_bytes);
    let mut reasons = Vec::new();
    if !dev.s2_eligible {
        reasons.push("protected_or_ineligible_target".to_string());
    }
    if planned_bytes == 0 || planned_bytes > max_plan_bytes {
        reasons.push("insufficient_free_space_after_reserve".to_string());
    }
    if !consent_fresh {
        reasons.push("missing_or_expired_consent".to_string());
    }
    DesktopPlanEvaluation {
        allowed: reasons.is_empty(),
        reserve_bytes,
        max_plan_bytes,
        reasons,
    }
}

#[tauri::command]
pub fn start_simulated_job(
    state: tauri::State<'_, DesktopSimState>,
    device_id: String,
    planned_bytes: u64,
) -> Result<DesktopJobStatus, String> {
    let job_id = format!("sim-{device_id}");
    let status = DesktopJobStatus {
        job_id: job_id.clone(),
        device_id,
        phase: "running".to_string(),
        planned_bytes,
        verified_bytes: planned_bytes / 2,
        mismatch_bytes: 0,
        terminal_state: None,
        verdict: None,
    };
    state
        .jobs
        .lock()
        .map_err(|_| "lock poisoned".to_string())?
        .insert(job_id, status.clone());
    Ok(status)
}

#[tauri::command]
pub fn cancel_simulated_job(
    state: tauri::State<'_, DesktopSimState>,
    job_id: String,
) -> Result<DesktopJobStatus, String> {
    let mut guard = state.jobs.lock().map_err(|_| "lock poisoned".to_string())?;
    let job = guard
        .get_mut(&job_id)
        .ok_or_else(|| "unknown job".to_string())?;
    let summary = Evidence {
        source: Source::Fixture,
        operation: Operation::Verify,
        state: State::Cancelled,
        reported_bytes: Some(job.planned_bytes),
        planned_bytes: Some(job.planned_bytes),
        verified_bytes: job.verified_bytes,
        mismatch_bytes: job.mismatch_bytes,
        findings: Vec::new(),
    }
    .evaluate()
    .map_err(|e| format!("{e:?}"))?;

    job.phase = "finished".to_string();
    job.terminal_state = Some("cancelled".to_string());
    job.verdict = Some(summary.verdict().as_str().to_string());
    Ok(job.clone())
}

#[tauri::command]
pub fn get_job_progress(
    state: tauri::State<'_, DesktopSimState>,
    job_id: String,
) -> Result<DesktopJobStatus, String> {
    state
        .jobs
        .lock()
        .map_err(|_| "lock poisoned".to_string())?
        .get(&job_id)
        .cloned()
        .ok_or_else(|| "unknown job".to_string())
}

#[tauri::command]
pub fn get_validated_result(
    state: tauri::State<'_, DesktopSimState>,
    job_id: String,
) -> Result<DesktopJobStatus, String> {
    get_job_progress(state, job_id)
}

pub fn run() {
    tauri::Builder::default()
        .manage(DesktopSimState::default())
        .invoke_handler(tauri::generate_handler![
            list_synthetic_devices,
            get_synthetic_device,
            load_fixture_summary,
            evaluate_synthetic_plan,
            start_simulated_job,
            cancel_simulated_job,
            get_job_progress,
            get_validated_result
        ])
        .run(tauri::generate_context!())
        .expect("error running FlashScope desktop simulation");
}
