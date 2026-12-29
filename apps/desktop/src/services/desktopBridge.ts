import { DIAGNOSTIC_FIXTURES } from '../data/fixtures';
import { SYNTHETIC_DEVICES } from '../data/syntheticDevices';
import type {
  FindingCode,
  SimulatedJobState,
  SummaryState,
  SummaryV1,
  SummaryVerdict,
  SyntheticDevice,
} from '../types/flashscope';

declare global {
  interface Window {
    __TAURI_INTERNALS__?: {
      invoke?: <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>;
    };
  }
}

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && typeof window.__TAURI_INTERNALS__?.invoke === 'function';
}

async function tauriInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T | null> {
  if (!isTauriRuntime()) {
    return null;
  }
  try {
    return (await window.__TAURI_INTERNALS__!.invoke!<T>(cmd, args)) ?? null;
  } catch {
    return null;
  }
}

/**
 * Derive authoritative v1 verdict matching `crates/core/src/summary.rs` precedence:
 * 1. mismatch_bytes > 0 or address_alias -> unsafe
 * 2. read_error -> attention
 * 3. state != completed or verified != planned -> incomplete
 * 4. inspect -> unknown
 * 5. otherwise -> passed_scope
 */
export function reduceSummaryVerdict(
  operation: 'inspect' | 'verify',
  state: SummaryState,
  plannedBytes: number | null,
  verifiedBytes: number,
  mismatchBytes: number,
  findings: FindingCode[],
): SummaryVerdict {
  if (mismatchBytes > 0 || findings.includes('address_alias')) {
    return 'unsafe';
  }
  if (findings.includes('read_error')) {
    return 'attention';
  }
  if (state !== 'completed' || (operation === 'verify' && verifiedBytes !== plannedBytes)) {
    return 'incomplete';
  }
  if (operation === 'inspect') {
    return 'unknown';
  }
  return 'passed_scope';
}

type Descriptor = Pick<SyntheticDevice, 'id' | 'name' | 'freeBytes' | 's2Eligible' | 'defaultFixtureId'>;

export async function listSyntheticDevices(): Promise<SyntheticDevice[]> {
  const rows = await tauriInvoke<Descriptor[]>('list_synthetic_devices');
  if (!rows) return SYNTHETIC_DEVICES;
  // Native descriptors are a subset. Keep the topology, telemetry and UI ordering.
  return SYNTHETIC_DEVICES.map(device => {
    const row = rows.find(item => item.id === device.id);
    return row ? { ...device, ...row } : device;
  });
}

export async function getSyntheticDevice(deviceId: string): Promise<SyntheticDevice | undefined> {
  return (await listSyntheticDevices()).find(d => d.id === deviceId);
}

export async function loadFixtureSummary(fixtureId: string): Promise<SummaryV1> {
  const fromRust = await tauriInvoke<SummaryV1>('load_fixture_summary', { fixtureId });
  return fromRust ?? DIAGNOSTIC_FIXTURES[fixtureId] ?? DIAGNOSTIC_FIXTURES.unknown;
}

export interface PlanEvaluationResult {
  allowed: boolean;
  reserveBytes: number;
  maxPlanBytes: number;
  reasons: string[];
}

export async function evaluateSyntheticPlan(
  device: SyntheticDevice,
  plannedBytes: number,
  consentFresh: boolean,
): Promise<PlanEvaluationResult> {
  const reserveBytes = Math.max(256 * 1024 * 1024, Math.ceil(device.freeBytes * 0.05));
  const maxPlanBytes = Math.max(0, device.freeBytes - reserveBytes);
  const reasons: string[] = [];

  if (!device.s2Eligible) {
    reasons.push(...device.s2BlockReasons);
  }
  if (plannedBytes <= 0 || plannedBytes > maxPlanBytes) {
    reasons.push('Insufficient free space after mandatory 256 MiB / 5% reserve.');
  }
  if (!consentFresh) {
    reasons.push('Fresh explicit operator confirmation (60s monotonic window) required.');
  }

  return {
    allowed: reasons.length === 0,
    reserveBytes,
    maxPlanBytes,
    reasons,
  };
}

export function createInitialJob(deviceId: string, plannedBytes: number): SimulatedJobState {
  return {
    jobId: `sim-job-${deviceId}`,
    deviceId,
    phase: 'consent_preview',
    plannedBytes,
    verifiedBytes: 0,
    mismatchBytes: 0,
    findings: [],
    terminalState: null,
    verdict: null,
    progressPercent: 0,
  };
}
