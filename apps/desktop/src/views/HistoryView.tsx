import React, { useMemo, useState } from 'react';
import { VerdictBadge } from '../components/Badge';
import { EChartBox } from '../components/EChartBox';
import type { SummaryVerdict, SyntheticDevice } from '../types/flashscope';

interface SimHistoryRow {
  id: string;
  date: string;
  method: string;
  cachePolicy: 'Direct I/O' | 'Buffered';
  mbPerSec: number;
  verdict: SummaryVerdict;
  comparable: boolean;
  exclusionReason?: string;
}

export const HistoryView: React.FC<{ device: SyntheticDevice }> = ({ device }) => {
  const [onlyComparable, setOnlyComparable] = useState(true);

  const rows: SimHistoryRow[] = [
    {
      id: 'run-103',
      date: '2026-12-28',
      method: 'V01-1.0',
      cachePolicy: 'Direct I/O',
      mbPerSec: 184.2,
      verdict: device.strongestVerdict,
      comparable: true,
    },
    {
      id: 'run-102',
      date: '2026-12-15',
      method: 'V01-1.0',
      cachePolicy: 'Direct I/O',
      mbPerSec: 186.0,
      verdict: 'passed_scope',
      comparable: true,
    },
    {
      id: 'run-101',
      date: '2026-12-01',
      method: 'V01-1.0',
      cachePolicy: 'Buffered',
      mbPerSec: 410.5,
      verdict: 'passed_scope',
      comparable: false,
      exclusionReason: 'Excluded: Buffered I/O cannot enter Direct I/O trend',
    },
  ];

  const visible = onlyComparable ? rows.filter((r) => r.comparable) : rows;

  const trendOption = useMemo(
    () => ({
      tooltip: { trigger: 'axis' as const },
      grid: { left: 48, right: 20, top: 20, bottom: 28 },
      xAxis: { type: 'category' as const, data: visible.map((r) => r.date), axisLabel: { color: '#94a3b8' } },
      yAxis: { type: 'value' as const, name: 'MB/s', axisLabel: { color: '#94a3b8' } },
      series: [{ type: 'line' as const, data: visible.map((r) => r.mbPerSec), itemStyle: { color: '#2563eb' } }],
    }),
    [visible],
  );

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-lg font-semibold tracking-tight">Device History (Simulated In-Memory)</h1>
          <p className="text-xs mt-0.5" style={{ color: 'var(--text-muted)' }}>
            Simulated local sessions for {device.name}. Genuine SQLite persistence awaits FS-013 backend wiring.
          </p>
        </div>
        <label className="flex items-center gap-2 text-xs cursor-pointer">
          <input
            type="checkbox"
            checked={onlyComparable}
            onChange={(e) => setOnlyComparable(e.target.checked)}
          />
          <span>Comparable runs only</span>
        </label>
      </div>

      <section className="rounded-md border p-4" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
        <h2 className="text-sm font-semibold mb-2">Comparable Performance Trend</h2>
        <EChartBox option={trendOption} height={190} ariaLabel="Simulated historical performance trend" />
      </section>

      <section className="rounded-md border overflow-hidden" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
        <table className="w-full text-left text-xs">
          <thead style={{ backgroundColor: 'var(--bg-surface-alt)', color: 'var(--text-muted)' }}>
            <tr>
              <th className="px-4 py-2">Run ID</th>
              <th className="px-4 py-2">Date</th>
              <th className="px-4 py-2">Cache Policy</th>
              <th className="px-4 py-2">Throughput</th>
              <th className="px-4 py-2">Verdict</th>
              <th className="px-4 py-2">Comparability</th>
            </tr>
          </thead>
          <tbody className="divide-y" style={{ borderColor: 'var(--border-subtle)' }}>
            {visible.map((r) => (
              <tr key={r.id}>
                <td className="px-4 py-2 font-mono">{r.id}</td>
                <td className="px-4 py-2 font-mono">{r.date}</td>
                <td className="px-4 py-2">{r.cachePolicy}</td>
                <td className="px-4 py-2 font-mono tabular-nums">{r.mbPerSec.toFixed(1)} MB/s</td>
                <td className="px-4 py-2"><VerdictBadge verdict={r.verdict} /></td>
                <td className="px-4 py-2" style={{ color: r.comparable ? 'var(--status-verified)' : 'var(--status-warning)' }}>
                  {r.comparable ? 'Comparable' : r.exclusionReason}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>
    </div>
  );
};
