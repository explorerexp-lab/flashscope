import React, { useState } from 'react';
import type { SyntheticDevice } from '../types/flashscope';

export const RetentionView: React.FC<{ device: SyntheticDevice }> = ({ device }) => {
  const [intervalDays, setIntervalDays] = useState<7 | 30 | 90>(30);

  const corrupted = device.strongestVerdict === 'unsafe' ? 2 : 0;
  const missing = device.strongestVerdict === 'incomplete' ? 4 : 0;
  const verified = 256 - corrupted - missing;

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-lg font-semibold tracking-tight">Data Retention Verification (Simulated)</h1>
          <p className="text-xs mt-0.5" style={{ color: 'var(--text-muted)' }}>
            Manifest verification against BLAKE3 chunk baselines for {device.name}.
          </p>
        </div>
        <select
          aria-label="Retention interval"
          value={intervalDays}
          onChange={(e) => setIntervalDays(Number(e.target.value) as 7 | 30 | 90)}
          className="rounded border px-2.5 py-1.5 text-xs"
          style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-strong)' }}
        >
          <option value={7}>7-day interval</option>
          <option value={30}>30-day interval</option>
          <option value={90}>90-day interval</option>
        </select>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-4 gap-3">
        <div className="rounded-md border p-3" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
          <div className="text-xs" style={{ color: 'var(--text-muted)' }}>Manifest Algorithm</div>
          <div className="text-sm font-semibold font-mono mt-1">BLAKE3 (4 MiB chunks)</div>
          <div className="text-[11px]" style={{ color: 'var(--text-muted)' }}>Version 1 · 256 chunks</div>
        </div>
        <div className="rounded-md border p-3" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
          <div className="text-xs" style={{ color: 'var(--text-muted)' }}>Verified Chunks</div>
          <div className="text-sm font-semibold font-mono tabular-nums mt-1" style={{ color: 'var(--status-verified)' }}>
            {verified} / 256
          </div>
        </div>
        <div className="rounded-md border p-3" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
          <div className="text-xs" style={{ color: 'var(--text-muted)' }}>Missing / Corrupted</div>
          <div className="text-sm font-semibold font-mono tabular-nums mt-1" style={{ color: corrupted > 0 ? 'var(--status-unsafe)' : 'var(--text-primary)' }}>
            {missing} missing · {corrupted} corrupted
          </div>
        </div>
        <div className="rounded-md border p-3" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
          <div className="text-xs" style={{ color: 'var(--text-muted)' }}>Elapsed Interval</div>
          <div className="text-sm font-semibold font-mono tabular-nums mt-1">{intervalDays} days (±2s clock)</div>
          <div className="text-[11px]" style={{ color: 'var(--text-muted)' }}>Unpowered time is user-attested</div>
        </div>
      </div>

      <section className="rounded-md border p-4 space-y-2 text-xs" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)', color: 'var(--text-secondary)' }}>
        <h2 className="text-sm font-semibold" style={{ color: 'var(--text-primary)' }}>
          Retention Uncertainty & Scope Notice
        </h2>
        <p>
          • A passing retention check establishes integrity only for the observed {intervalDays}-day interval and tested manifest chunks.
        </p>
        <p>
          • Continuous unpowered storage between checks is user-attested; FlashScope never extrapolates future NAND charge retention.
        </p>
      </section>
    </div>
  );
};
