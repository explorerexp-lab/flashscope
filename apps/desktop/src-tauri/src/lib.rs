//! Minimal, restricted Tauri 2 bridge for FlashScope (`FS-017`).
//! Simulation-only: no shell execution, no raw device access, no network listeners.

use flashscope_core::summary::{Evidence, Operation, Source, State};
use flashscope_fixtures::{CASES, decode};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Mutex;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopDeviceDescriptor {
    pub id: String,
    pub name: String,
    pub s2_eligible: bool,
    pub free_bytes: u64,
    pub default_fixture_id: String,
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
    let catalog: BTreeMap<String, DesktopDeviceDescriptor> =
        serde_json::from_str(include_str!("../../src/data/descriptors.json"))
            .expect("invalid embedded simulation catalog");
    catalog.into_values().collect()
}

#[tauri::command]
fn list_synthetic_devices() -> Vec<DesktopDeviceDescriptor> {
    synthetic_catalog()
}

#[tauri::command]
fn get_synthetic_device(device_id: String) -> Option<DesktopDeviceDescriptor> {
    synthetic_catalog().into_iter().find(|d| d.id == device_id)
}

#[tauri::command]
fn load_fixture_summary(fixture_id: String) -> Result<serde_json::Value, String> {
    let (_, raw) = CASES
        .iter()
        .find(|(name, _)| *name == fixture_id)
        .ok_or("unknown fixture case")?;
    decode(raw).map_err(|e| format!("{e:?}"))?;
    serde_json::from_str(raw).map_err(|e| e.to_string())
}

#[tauri::command]
fn evaluate_synthetic_plan(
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
    let reserve_bytes = flashscope_core::policy::required_reserve_bytes(dev.free_bytes);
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
fn start_simulated_job(
    state: tauri::State<'_, DesktopSimState>,
    device_id: String,
    planned_bytes: u64,
    consent_fresh: bool,
) -> Result<DesktopJobStatus, String> {
    let plan = evaluate_synthetic_plan(device_id.clone(), planned_bytes, consent_fresh);
    if !plan.allowed {
        return Err(plan.reasons.join(", "));
    }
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
fn cancel_simulated_job(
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
fn get_job_progress(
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
fn get_validated_result(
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_cases_return_validated_wire_objects() {
        for (name, raw) in CASES {
            let value = load_fixture_summary(name.to_string()).unwrap();
            assert_eq!(
                value,
                serde_json::from_str::<serde_json::Value>(raw).unwrap()
            );
        }
        assert!(load_fixture_summary("../verified".into()).is_err());
    }

    #[test]
    fn simulation_catalog_matches_fixture_and_plan_contracts() {
        let devices = list_synthetic_devices();
        assert_eq!(devices.len(), 12);
        for d in devices {
            assert!(load_fixture_summary(d.default_fixture_id.clone()).is_ok());
            let json = serde_json::to_value(&d).unwrap();
            assert_eq!(json["s2Eligible"], d.s2_eligible);
            assert_eq!(json["freeBytes"], d.free_bytes);
            assert!(!evaluate_synthetic_plan(d.id.clone(), 1024, false).allowed);
            assert_eq!(
                evaluate_synthetic_plan(d.id, 1024, true).allowed,
                d.s2_eligible && d.free_bytes > 268435456
            );
        }
    }
}
