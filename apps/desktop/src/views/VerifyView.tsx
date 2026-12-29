import React, { useState } from 'react';
import { Play, ShieldAlert, Square } from 'lucide-react';
import { VerdictBadge } from '../components/Badge';
import { DIAGNOSTIC_FIXTURES } from '../data/fixtures';
import {
  evaluateSyntheticPlan,
  reduceSummaryVerdict,
} from '../services/desktopBridge';
import { formatBytesBinary, formatBytesDecimal } from '../utils/format';
import type {
  LogicalRegion,
  SimulatedJobState,
  SummaryV1,
  SyntheticDevice,
} from '../types/flashscope';

interface VerifyViewProps {
  device: SyntheticDevice;
  job: SimulatedJobState;
  onUpdateJob: (job: SimulatedJobState) => void;
}

const REGION_STYLE: Record<LogicalRegion['status'], { label: string; color: string }> = {
  untested: { label: 'Untested', color: 'var(--border-strong)' },
  verified: { label: 'Verified', color: 'var(--status-verified)' },
  slow: { label: 'Slow', color: 'var(--status-warning)' },
  corrupted: { label: 'Corrupted', color: 'var(--status-unsafe)' },
  unreadable: { label: 'Unreadable', color: '#ea580c' },
  suspected_alias: { label: 'Suspected Alias', color: 'var(--status-alias)' },
};

export const VerifyView: React.FC<VerifyViewProps> = ({ device, job, onUpdateJob }) => {
  const [scopeGiB, setScopeGiB] = useState<number>(job.plannedBytes / 2 ** 30 || 1);
  const [approvedAt, setApprovedAt] = useState<number | null>(null);
  const busy = job.phase === 'running' || job.phase === 'draining';
  const scenario = DIAGNOSTIC_FIXTURES[device.defaultFixtureId];
  const [selectedFixtureId, setSelectedFixtureId] = useState<string>(device.defaultFixtureId);
  const [planErrors, setPlanErrors] = useState<string[]>([]);
  const [selectedRegionIndex, setSelectedRegionIndex] = useState<number>(0);

  const selectedRegion =
    device.logicalRegions.find((r) => r.index === selectedRegionIndex) ??
    device.logicalRegions[0];
  const testedRegionCount = device.logicalRegions.filter((r) => r.status !== 'untested').length;

  const plannedBytes = scopeGiB * 1024 * 1024 * 1024;
  const reserveBytes = Math.max(256 * 1024 * 1024, Math.ceil(device.freeBytes * 0.05));
  const activeFixture: SummaryV1 = DIAGNOSTIC_FIXTURES[selectedFixtureId] ?? DIAGNOSTIC_FIXTURES.unknown;

  const handleStart = async () => {
    const consentConfirmed = approvedAt !== null && performance.now() - approvedAt < 60_000;
    setApprovedAt(null);
    const evalRes = await evaluateSyntheticPlan(device, plannedBytes, consentConfirmed);
    if (!evalRes.allowed) {
      setPlanErrors(evalRes.reasons);
      onUpdateJob({
        jobId: `sim-refused-${device.id}`,
        deviceId: device.id,
        phase: 'finished',
        plannedBytes,
        verifiedBytes: 0,
        mismatchBytes: 0,
        findings: [],
        terminalState: 'refused',
        verdict: reduceSummaryVerdict('verify', 'refused', plannedBytes, 0, 0, []),
        progressPercent: 0,
      });
      return;
    }

    setPlanErrors([]);
    const halfBytes = Math.min(Math.floor(plannedBytes / 2), Number(scenario.verified_bytes));
    onUpdateJob({
      jobId: `sim-run-${device.id}`,
      deviceId: device.id,
      phase: 'running',
      plannedBytes,
      verifiedBytes: halfBytes,
      mismatchBytes: 0,
      findings: [],
      terminalState: null,
      verdict: null,
      progressPercent: 100 * halfBytes / plannedBytes,
    });
  };

  const handleComplete = () => {
    // Never extrapolate a fixture pass to a larger requested scope.
    const verifiedBytes = Number(scenario.verified_bytes);
    const mismatchBytes = Number(scenario.mismatch_bytes);
    const state = scenario.operation === 'inspect' ? 'interrupted' : scenario.state;
    onUpdateJob({
      ...job,
      phase: 'finished',
      verifiedBytes,
      mismatchBytes,
      findings: scenario.findings,
      terminalState: state,
      verdict: reduceSummaryVerdict('verify', state, job.plannedBytes, verifiedBytes,
        mismatchBytes, scenario.findings),
      progressPercent: 100 * (verifiedBytes + mismatchBytes) / job.plannedBytes,
    });
  };

  const handleCancel = () => {
    // Transition through draining -> cancelled; incomplete test never appears successful
    const verdict = reduceSummaryVerdict(
      'verify',
      'cancelled',
      job.plannedBytes,
      job.verifiedBytes,
      job.mismatchBytes,
      job.findings,
    );
    onUpdateJob({
      ...job,
      phase: 'draining',
      terminalState: 'cancelled',
      verdict,
    });
    setTimeout(() => {
      onUpdateJob({
        ...job,
        phase: 'finished',
        terminalState: 'cancelled',
        verdict,
      });
    }, 50);
  };

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-lg font-semibold tracking-tight">Capacity & Integrity Verification</h1>
          <p className="text-xs mt-0.5" style={{ color: 'var(--text-muted)' }}>
            Simulation only. Completion replays the device’s default case, covering at most 1 GiB. The fixture inspector is independent.
          </p>
        </div>
      </div>

      {/* Consent & Plan Preview */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        <section className="rounded-md border p-4 space-y-3" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
          <h2 className="text-sm font-semibold">Frozen S2 Plan & Consent Preview</h2>
          <dl className="grid grid-cols-2 gap-2 text-xs">
            <dt style={{ color: 'var(--text-muted)' }}>Target</dt>
            <dd className="font-mono">{device.name}</dd>
            <dt style={{ color: 'var(--text-muted)' }}>Scope (GiB)</dt>
            <dd>
              <select
                aria-label="Verification scope in GiB"
                value={scopeGiB}
                disabled={busy}
                onChange={(e) => { setScopeGiB(Number(e.target.value)); setApprovedAt(null); }}
                className="rounded border px-2 py-0.5 font-mono text-xs"
                style={{ backgroundColor: 'var(--bg-surface-alt)', borderColor: 'var(--border-strong)' }}
              >
                <option value={1}>1 GiB (~15 s sim)</option>
                <option value={4}>4 GiB (~45 s sim)</option>
                <option value={8}>8 GiB (~90 s sim)</option>
              </select>
            </dd>
            <dt style={{ color: 'var(--text-muted)' }}>Planned Bytes</dt>
            <dd className="font-mono tabular-nums">{formatBytesBinary(plannedBytes)}</dd>
            <dt style={{ color: 'var(--text-muted)' }}>Mandatory Reserve</dt>
            <dd className="font-mono tabular-nums">{formatBytesBinary(reserveBytes)}</dd>
          </dl>

          <div className="p-2.5 rounded border text-xs" style={{ backgroundColor: 'var(--status-warning-soft)', borderColor: 'var(--status-warning)', color: 'var(--status-warning)' }}>
            <strong>Data-loss warning:</strong> S2 free-space writes can destroy data on dishonest/counterfeit media. Only run on expendable targets.
          </div>

          <label className="flex items-center gap-2 text-xs cursor-pointer">
            <input
              type="checkbox"
              disabled={busy}
              checked={approvedAt !== null}
              onChange={(e) => setApprovedAt(e.target.checked ? performance.now() : null)}
            />
            <span>I confirm backups exist and this simulated device is expendable (60s consent window).</span>
          </label>

          {planErrors.length > 0 && (
            <div role="alert" className="p-2.5 rounded border text-xs space-y-1" style={{ backgroundColor: 'var(--status-unsafe-soft)', borderColor: 'var(--status-unsafe)', color: 'var(--status-unsafe)' }}>
              <div className="font-semibold flex items-center gap-1.5">
                <ShieldAlert className="w-4 h-4" />
                Operation Refused by Policy
              </div>
              {planErrors.map((err) => (
                <div key={err}>• {err}</div>
              ))}
            </div>
          )}

          <div className="flex items-center gap-2 pt-1">
            <button
              type="button"
              onClick={handleStart}
              disabled={job.phase === 'running' || job.phase === 'draining'}
              className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded text-xs font-medium text-white disabled:opacity-50"
              style={{ backgroundColor: 'var(--accent-primary)' }}
            >
              <Play className="w-3.5 h-3.5" />
              Start Simulated Verify
            </button>
            {job.phase === 'running' && (
              <>
                <button
                  type="button"
                  onClick={handleComplete}
                  className="px-3 py-1.5 rounded text-xs font-medium border"
                  style={{ borderColor: 'var(--status-verified)', color: 'var(--status-verified)' }}
                >
                  Simulate Completion
                </button>
                <button
                  type="button"
                  onClick={handleCancel}
                  className="inline-flex items-center gap-1 px-3 py-1.5 rounded text-xs font-medium border"
                  style={{ borderColor: 'var(--status-unsafe)', color: 'var(--status-unsafe)' }}
                >
                  <Square className="w-3 h-3" />
                  Cancel Safely
                </button>
              </>
            )}
          </div>

          {job.phase !== 'idle' && (
            <div className="pt-2 border-t text-xs space-y-1" style={{ borderColor: 'var(--border-subtle)' }}>
              <div className="flex items-center justify-between">
                <span>Phase: <strong className="font-mono uppercase">{job.phase}</strong></span>
                {job.verdict && <VerdictBadge verdict={job.verdict} />}
              </div>
              <div className="font-mono tabular-nums" style={{ color: 'var(--text-secondary)' }}>
                State: {job.terminalState ?? 'running'} · Verified: {formatBytesBinary(job.verifiedBytes)} / {formatBytesBinary(job.plannedBytes)}
              </div>
            </div>
          )}
        </section>

        {/* Fixture replay inspector */}
        <section className="rounded-md border p-4 space-y-3" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
          <div className="flex items-center justify-between">
            <h2 className="text-sm font-semibold">Diagnostic Fixture Inspector (8 Core Cases)</h2>
            <select
              aria-label="Select diagnostic fixture"
              value={selectedFixtureId}
              onChange={(e) => setSelectedFixtureId(e.target.value)}
              className="rounded border px-2 py-1 text-xs font-mono"
              style={{ backgroundColor: 'var(--bg-surface-alt)', borderColor: 'var(--border-strong)' }}
            >
              {Object.keys(DIAGNOSTIC_FIXTURES).map((k) => (
                <option key={k} value={k}>
                  {k}
                </option>
              ))}
            </select>
          </div>
          <div className="flex items-center justify-between p-2.5 rounded border" style={{ borderColor: 'var(--border-subtle)', backgroundColor: 'var(--bg-surface-alt)' }}>
            <span className="text-xs font-mono">
              op={activeFixture.operation} · state={activeFixture.state}
            </span>
            <VerdictBadge verdict={activeFixture.verdict} />
          </div>
          <dl className="grid grid-cols-2 gap-2 text-xs font-mono tabular-nums">
            <dt style={{ color: 'var(--text-muted)' }}>reported_bytes</dt>
            <dd>{activeFixture.reported_bytes ? formatBytesDecimal(Number(activeFixture.reported_bytes)) : 'null'}</dd>
            <dt style={{ color: 'var(--text-muted)' }}>planned_bytes</dt>
            <dd>{activeFixture.planned_bytes ? formatBytesBinary(Number(activeFixture.planned_bytes)) : 'null'}</dd>
            <dt style={{ color: 'var(--text-muted)' }}>verified_bytes</dt>
            <dd>{activeFixture.verified_bytes}</dd>
            <dt style={{ color: 'var(--text-muted)' }}>mismatch_bytes</dt>
            <dd>{activeFixture.mismatch_bytes}</dd>
            <dt style={{ color: 'var(--text-muted)' }}>findings</dt>
            <dd>{activeFixture.findings.length > 0 ? activeFixture.findings.join(', ') : '[]'}</dd>
          </dl>
        </section>
      </div>

      {/* Logical Storage Region Map (explicitly NOT physical NAND) */}
      <section className="rounded-md border p-4" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
        <div className="flex flex-wrap items-center justify-between gap-2 mb-3">
          <div>
            <h2 className="text-sm font-semibold">Logical Storage Region Map (Synthetic)</h2>
            <p className="text-[11px]" style={{ color: 'var(--text-muted)' }}>
              Represents logical file/offset regions only — never physical NAND flash blocks. Tested: {testedRegionCount}/{device.logicalRegions.length}.
            </p>
          </div>
          <div className="flex flex-wrap items-center gap-3 text-[11px]">
            {Object.entries(REGION_STYLE).map(([key, spec]) => (
              <span key={key} className="inline-flex items-center gap-1">
                <span className="w-2.5 h-2.5 rounded-sm inline-block" style={{ backgroundColor: spec.color }} />
                {spec.label}
              </span>
            ))}
          </div>
        </div>
        <div className="grid grid-cols-8 sm:grid-cols-16 gap-1.5" role="group" aria-label="Logical storage regions">
          {device.logicalRegions.map((reg) => {
            const isSelected = selectedRegion?.index === reg.index;
            return (
              <button
                key={reg.index}
                type="button"
                aria-pressed={isSelected}
                aria-label={`Region ${reg.index} (${reg.offsetLabel}): ${REGION_STYLE[reg.status].label}`}
                title={`Region ${reg.index} (${reg.offsetLabel}): ${REGION_STYLE[reg.status].label}`}
                onClick={() => setSelectedRegionIndex(reg.index)}
                onMouseEnter={() => setSelectedRegionIndex(reg.index)}
                className="h-6 rounded-sm border text-[10px] font-mono flex items-center justify-center text-white focus:outline-none"
                style={{
                  backgroundColor: REGION_STYLE[reg.status].color,
                  borderColor: isSelected ? '#ffffff' : 'var(--border-subtle)',
                  boxShadow: isSelected ? '0 0 0 2px var(--accent-primary)' : 'none',
                }}
              >
                {reg.index}
              </button>
            );
          })}
        </div>
        {selectedRegion && (
          <div
            className="mt-3 p-2.5 rounded border text-xs flex flex-wrap items-center justify-between gap-2"
            style={{ backgroundColor: 'var(--bg-surface-alt)', borderColor: 'var(--border-subtle)' }}
          >
            <div className="font-mono">
              <strong>Region {selectedRegion.index}</strong> · Offset: {selectedRegion.offsetLabel} · Status:{' '}
              {REGION_STYLE[selectedRegion.status].label} ({selectedRegion.status === 'untested' ? 'Untested' : 'Tested'})
            </div>
            <div style={{ color: 'var(--text-secondary)' }}>
              {selectedRegion.status === 'verified'
                ? 'Read-back digest matched planned pattern.'
                : selectedRegion.status === 'corrupted'
                  ? 'Byte mismatch detected during read-back.'
                  : selectedRegion.status === 'suspected_alias'
                    ? 'Earlier logical region overwritten by later write (alias signature).'
                    : selectedRegion.status === 'unreadable'
                      ? 'I/O read error prevented verification.'
                      : selectedRegion.status === 'slow'
                        ? 'Completed with elevated latency.'
                        : 'Not yet written or verified in this scope.'}
            </div>
          </div>
        )}
      </section>
    </div>
  );
};
