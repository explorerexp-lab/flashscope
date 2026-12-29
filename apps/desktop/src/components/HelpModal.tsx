import React, { useEffect, useMemo, useRef, useState } from 'react';
import { X } from 'lucide-react';
import { STORAGE_GLOSSARY } from '../data/glossary';
import type { NavSection } from '../types/flashscope';

const SECTION_HELP: Record<NavSection, { title: string; body: string }> = {
  overview: {
    title: 'Overview',
    body: 'Summarises synthetic device inventory, strongest findings, and diagnostic capabilities. Never combines missing SMART telemetry into a synthetic health score.',
  },
  devices: {
    title: 'Device Explorer',
    body: 'Visualises the storage hierarchy from physical connection to mount point and supports side-by-side device comparison. S2 write eligibility requires a single external disposable medium with no protected siblings or shared pools.',
  },
  health: {
    title: 'Health Monitor',
    body: 'Separates ATA, NVMe, SCSI, and USB storage without SMART telemetry. Standard mode shows plain-language guidance; Expert mode exposes searchable, sortable raw attributes, thresholds, and provenance.',
  },
  verify: {
    title: 'Capacity & Integrity Verification',
    body: 'Demonstrates S2 consent gating, reserve headroom (max 256 MiB or 5%), draining on cancellation, and interactive logical storage region maps. Logical offsets do not represent physical NAND.',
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
  const [query, setQuery] = useState('');
  const closeBtnRef = useRef<HTMLButtonElement | null>(null);

  useEffect(() => {
    if (open) {
      closeBtnRef.current?.focus();
    }
  }, [open]);

  const filteredGlossary = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return STORAGE_GLOSSARY;
    return STORAGE_GLOSSARY.filter(
      (g) => g.term.toLowerCase().includes(q) || g.summary.toLowerCase().includes(q),
    );
  }, [query]);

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
        className="w-full max-w-lg max-h-[85vh] flex flex-col rounded-md border p-5 shadow-lg"
        style={{
          backgroundColor: 'var(--bg-surface)',
          borderColor: 'var(--border-strong)',
        }}
      >
        <div className="flex items-center justify-between mb-3 shrink-0">
          <h2 id="help-dialog-title" className="text-base font-semibold">
            {info.title} — Help & Glossary
          </h2>
          <button
            ref={closeBtnRef}
            type="button"
            aria-label="Close help"
            onClick={onClose}
            className="p-1 rounded"
            style={{ color: 'var(--text-muted)' }}
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <p className="text-sm leading-relaxed shrink-0" style={{ color: 'var(--text-secondary)' }}>
          {info.body}
        </p>

        <div className="mt-3 p-2.5 rounded border text-xs shrink-0" style={{ borderColor: 'var(--border-subtle)', backgroundColor: 'var(--bg-surface-alt)' }}>
          <div className="font-semibold mb-1">Keyboard Shortcuts (Non-Destructive Only)</div>
          <div className="grid grid-cols-2 gap-x-3 gap-y-0.5 font-mono" style={{ color: 'var(--text-muted)' }}>
            <span>1–9: Switch view</span>
            <span>[ / ]: Switch device</span>
            <span>e: Standard / Expert</span>
            <span>,: Open Settings</span>
            <span>?: Toggle Help</span>
            <span>Esc: Close dialog</span>
          </div>
        </div>

        <div className="mt-3 flex items-center justify-between gap-2 shrink-0">
          <span className="text-xs font-semibold">Storage Glossary</span>
          <input
            type="search"
            aria-label="Search storage glossary"
            placeholder="Filter terms (SMART, TBW, IOPS…)"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            className="rounded border px-2 py-1 text-xs w-56"
            style={{
              backgroundColor: 'var(--bg-surface-alt)',
              borderColor: 'var(--border-strong)',
            }}
          />
        </div>

        <div className="mt-2 overflow-y-auto space-y-2 pr-1">
          {filteredGlossary.length === 0 ? (
            <div className="text-xs py-2" style={{ color: 'var(--text-muted)' }}>
              No glossary entries match “{query}”.
            </div>
          ) : (
            filteredGlossary.map((entry) => (
              <div
                key={entry.term}
                className="p-2 rounded border text-xs"
                style={{ borderColor: 'var(--border-subtle)', backgroundColor: 'var(--bg-surface-alt)' }}
              >
                <div className="font-semibold">{entry.term}</div>
                <div className="mt-0.5 leading-relaxed" style={{ color: 'var(--text-secondary)' }}>
                  {entry.summary}
                </div>
              </div>
            ))
          )}
        </div>

        <div className="mt-3 pt-2.5 border-t text-xs shrink-0" style={{ borderColor: 'var(--border-subtle)', color: 'var(--text-muted)' }}>
          All data shown in FlashScope Desktop v0.1.0-dev is synthetic simulation data.
        </div>
      </div>
    </div>
  );
};
