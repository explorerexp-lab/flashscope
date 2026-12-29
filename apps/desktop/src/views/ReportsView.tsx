import React from 'react';
import { DIAGNOSTIC_FIXTURES } from '../data/fixtures';
import type { SyntheticDevice } from '../types/flashscope';

export const ReportsView: React.FC<{ device: SyntheticDevice }> = ({ device }) => {
  const summary = DIAGNOSTIC_FIXTURES[device.defaultFixtureId] ?? DIAGNOSTIC_FIXTURES.unknown;
  const jsonPreview = JSON.stringify(summary, null, 2);

  return (
    <div className="space-y-4">
      <div>
        <h1 className="text-lg font-semibold tracking-tight">Redacted JSON Report Preview</h1>
        <p className="text-xs mt-0.5" style={{ color: 'var(--text-muted)' }}>
          Conforms to <span className="font-mono">contracts/summary.schema.json</span> v1. Serial numbers, mount paths, and raw logs are omitted.
        </p>
      </div>

      <section className="rounded-md border p-4" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
        <h2 className="text-sm font-semibold mb-2">Redacted Summary JSON ({device.defaultFixtureId})</h2>
        <pre
          className="p-3 rounded border text-xs font-mono overflow-x-auto"
          style={{
            backgroundColor: 'var(--bg-surface-alt)',
            borderColor: 'var(--border-subtle)',
            color: 'var(--text-primary)',
          }}
        >
          {jsonPreview}
        </pre>
      </section>

      <section className="rounded-md border p-4 space-y-2 text-xs" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)', color: 'var(--text-secondary)' }}>
        <h2 className="text-sm font-semibold" style={{ color: 'var(--text-primary)' }}>
          Interpreting FlashScope Evidence
        </h2>
        <p><strong>Unverified capacity:</strong> A 4 GiB test on a 64 GB drive proves only 4 GiB; remaining capacity stays unknown.</p>
        <p><strong>SMART limitations:</strong> Missing SMART over USB bridges never implies healthy or failing media.</p>
        <p><strong>Identity ambiguity:</strong> Duplicate serial numbers are never auto-merged into a single history profile.</p>
      </section>
    </div>
  );
};
