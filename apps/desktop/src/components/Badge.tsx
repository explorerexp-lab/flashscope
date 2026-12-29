import React from 'react';
import { verdictColors, verdictLabel } from '../utils/format';
import type { SummaryVerdict } from '../types/flashscope';

export const VerdictBadge: React.FC<{ verdict: SummaryVerdict }> = ({ verdict }) => {
  const { text, bg } = verdictColors(verdict);
  return (
    <span
      className="inline-flex items-center px-2 py-0.5 rounded text-xs font-medium tracking-tight"
      style={{ color: text, backgroundColor: bg }}
    >
      {verdictLabel(verdict)}
    </span>
  );
};

export const SimulationBadge: React.FC<{ compact?: boolean }> = ({ compact }) => (
  <span
    role="status"
    aria-label="Simulation Mode Active: Synthetic data only, no physical drives accessed"
    className="inline-flex items-center gap-1.5 px-2.5 py-1 rounded text-xs font-semibold tracking-wide border"
    style={{
      color: 'var(--status-warning)',
      backgroundColor: 'var(--status-warning-soft)',
      borderColor: 'var(--status-warning)',
    }}
  >
    <span className="w-1.5 h-1.5 rounded-full bg-current" aria-hidden="true" />
    {compact ? 'SIMULATION' : 'SIMULATION MODE · SYNTHETIC DATA ONLY'}
  </span>
);
