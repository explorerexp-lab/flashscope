import React from 'react';
import { X } from 'lucide-react';
import type { NavSection } from '../types/flashscope';

const SECTION_HELP: Record<NavSection, { title: string; body: string }> = {
  overview: {
    title: 'Overview',
    body: 'Summarises synthetic device inventory, strongest findings, and diagnostic capabilities. Never combines missing SMART telemetry into a synthetic health score.',
  },
  devices: {
    title: 'Device Explorer',
    body: 'Visualises the storage hierarchy from physical connection to mount point. S2 write eligibility requires a single external disposable medium with no protected siblings or shared pools.',
  },
  health: {
    title: 'Health Monitor',
    body: 'Separates ATA, NVMe, SCSI, and USB storage without SMART telemetry. Standard mode shows plain-language guidance; Expert mode exposes raw attributes, thresholds, and provenance.',
  },
  verify: {
    title: 'Capacity & Integrity Verification',
    body: 'Demonstrates S2 consent gating, reserve headroom (max 256 MiB or 5%), draining on cancellation, and logical storage region maps. Logical offsets do not represent physical NAND.',
  },
  benchmark: {
    title: 'Benchmark Studio',
    body: 'Displays simulated fio workload profiles with explicit MB/s vs MiB/s units, P50/P95/P99 latency distributions, and accessible tabular alternatives.',
  },
  retention: {
    title: 'Retention Verification',
    body: 'Compares chunk digests against a baseline manifest, distinguishing verified elapsed time from user-reported unpowered storage intervals.',
  },
  history: {
    title: 'Device History',
    body: 'Shows simulated in-memory diagnostic sessions and comparable-run exclusion reasons. Genuine SQLite persistence awaits FS-013 backend integration.',
  },
  reports: {
    title: 'Redacted Reports',
    body: 'Previews portable v1 summary JSON matching contracts/summary.schema.json with serials, paths, and raw logs omitted.',
  },
  settings: {
    title: 'Settings',
    body: 'Configures theme preference (System, Light, Dark) and Standard vs. Expert detail level.',
  },
};

export const HelpModal: React.FC<{
  section: NavSection;
  open: boolean;
  onClose: () => void;
}> = ({ section, open, onClose }) => {
  if (!open) return null;
  const info = SECTION_HELP[section];

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-labelledby="help-dialog-title"
      className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/50"
    >
      <div
        className="w-full max-w-md rounded-md border p-5 shadow-lg"
        style={{
          backgroundColor: 'var(--bg-surface)',
          borderColor: 'var(--border-strong)',
        }}
      >
        <div className="flex items-center justify-between mb-3">
          <h2 id="help-dialog-title" className="text-base font-semibold">
            {info.title} — Help
          </h2>
          <button
            type="button"
            aria-label="Close help"
            onClick={onClose}
            className="p-1 rounded"
            style={{ color: 'var(--text-muted)' }}
          >
            <X className="w-4 h-4" />
          </button>
        </div>
        <p className="text-sm leading-relaxed" style={{ color: 'var(--text-secondary)' }}>
          {info.body}
        </p>
        <div className="mt-4 pt-3 border-t text-xs" style={{ borderColor: 'var(--border-subtle)', color: 'var(--text-muted)' }}>
          All data shown in FlashScope Desktop v0.1.0-dev is synthetic simulation data.
        </div>
      </div>
    </div>
  );
};
