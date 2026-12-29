import React, { useMemo, useState } from 'react';
import { EChartBox } from '../components/EChartBox';
import { SYNTHETIC_FIO_PROFILES } from '../data/fixtures';
import { formatBytesBinary } from '../utils/format';
import type { SyntheticDevice } from '../types/flashscope';

export const BenchmarkView: React.FC<{ device: SyntheticDevice }> = ({ device }) => {
  const [profileId, setProfileId] = useState<string>(SYNTHETIC_FIO_PROFILES[0].id);
  const [showTable, setShowTable] = useState<boolean>(false);

  const profile =
    SYNTHETIC_FIO_PROFILES.find((p) => p.id === profileId) ?? SYNTHETIC_FIO_PROFILES[0];

  const bwOption = useMemo(
    () => ({
      tooltip: { trigger: 'axis' as const },
      legend: { data: ['Read (MiB/s)', 'Write (MiB/s)'], textStyle: { color: '#94a3b8' } },
      dataZoom: [{ type: 'inside' as const }, { type: 'slider' as const, height: 16, bottom: 6 }],
      grid: { left: 48, right: 20, top: 32, bottom: 64 },
      xAxis: {
        type: 'category' as const,
        data: profile.timeSeriesMiBs.map((pt) => `${pt.sec}s`),
        axisLabel: { color: '#94a3b8' },
      },
      yAxis: {
        type: 'value' as const,
        name: 'MiB/s',
        axisLabel: { color: '#94a3b8' },
        splitLine: { lineStyle: { color: 'rgba(148,163,184,0.18)' } },
      },
      series: [
        {
          name: 'Read (MiB/s)',
          type: 'line' as const,
          smooth: false,
          data: profile.timeSeriesMiBs.map((pt) => pt.readMiBs),
          itemStyle: { color: '#2563eb' },
        },
        {
          name: 'Write (MiB/s)',
          type: 'line' as const,
          smooth: false,
          data: profile.timeSeriesMiBs.map((pt) => pt.writeMiBs),
          itemStyle: { color: '#16a34a' },
        },
      ],
    }),
    [profile],
  );

  const latOption = useMemo(
    () => ({
      tooltip: { trigger: 'axis' as const },
      grid: { left: 60, right: 20, top: 24, bottom: 30 },
      xAxis: {
        type: 'category' as const,
        data: ['Avg', 'P50', 'P95', 'P99'],
        axisLabel: { color: '#94a3b8' },
      },
      yAxis: {
        type: 'value' as const,
        name: 'µs',
        axisLabel: { color: '#94a3b8' },
        splitLine: { lineStyle: { color: 'rgba(148,163,184,0.18)' } },
      },
      series: [
        {
          name: 'Latency (µs)',
          type: 'bar' as const,
          data: [
            profile.avgLatencyUs,
            profile.p50LatencyUs,
            profile.p95LatencyUs,
            profile.p99LatencyUs,
          ],
          itemStyle: { color: '#3b82f6' },
        },
      ],
    }),
    [profile],
  );

  const seqMbPerSec = ((profile.seqReadMiBs || profile.seqWriteMiBs) * 1.048576).toFixed(1);
  const seqMibPerSec = (profile.seqReadMiBs || profile.seqWriteMiBs).toFixed(1);

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div>
          <h1 className="text-lg font-semibold tracking-tight">Benchmark Studio (Simulated fio)</h1>
          <p className="text-xs mt-0.5" style={{ color: 'var(--text-muted)' }}>
            Synthetic measurements for <span className="font-mono">{device.name}</span> · No live fio execution.
          </p>
        </div>
        <div className="flex items-center gap-2">
          <select
            aria-label="Select fio benchmark profile"
            value={profileId}
            onChange={(e) => setProfileId(e.target.value)}
            className="rounded border px-2.5 py-1.5 text-xs"
            style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-strong)' }}
          >
            {SYNTHETIC_FIO_PROFILES.map((p) => (
              <option key={p.id} value={p.id}>
                {p.name} ({p.safetyClass})
              </option>
            ))}
          </select>
          <button
            type="button"
            onClick={() => setShowTable((v) => !v)}
            className="px-2.5 py-1.5 rounded border text-xs font-medium"
            style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-strong)' }}
          >
            {showTable ? 'Show Charts' : 'Accessible Table'}
          </button>
        </div>
      </div>

      {/* Metrics summary */}
      <div className="grid grid-cols-2 md:grid-cols-5 gap-3">
        <div className="rounded-md border p-3" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
          <div className="text-xs" style={{ color: 'var(--text-muted)' }}>Sustained Bandwidth</div>
          <div className="text-sm font-semibold font-mono tabular-nums mt-1">{seqMibPerSec} MiB/s</div>
          <div className="text-[11px] font-mono tabular-nums" style={{ color: 'var(--text-muted)' }}>
            {seqMbPerSec} MB/s (decimal)
          </div>
        </div>
        <div className="rounded-md border p-3" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
          <div className="text-xs" style={{ color: 'var(--text-muted)' }}>Random IOPS</div>
          <div className="text-sm font-semibold font-mono tabular-nums mt-1">
            {profile.randReadIops || profile.randWriteIops || '—'}
          </div>
          <div className="text-[11px]" style={{ color: 'var(--text-muted)' }}>
            QD{profile.queueDepth} · {profile.blockSize}
          </div>
        </div>
        <div className="rounded-md border p-3" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
          <div className="text-xs" style={{ color: 'var(--text-muted)' }}>P50 / P95 / P99 Latency</div>
          <div className="text-xs font-semibold font-mono tabular-nums mt-1">
            {profile.p50LatencyUs} / {profile.p95LatencyUs} / {profile.p99LatencyUs} µs
          </div>
          <div className="text-[11px]" style={{ color: 'var(--text-muted)' }}>Percentiles never averaged</div>
        </div>
        <div className="rounded-md border p-3" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
          <div className="text-xs" style={{ color: 'var(--text-muted)' }}>Consistency & Cache</div>
          <div className="text-sm font-semibold font-mono tabular-nums mt-1">{profile.consistencyPercent}%</div>
          <div className="text-[11px]" style={{ color: 'var(--text-muted)' }}>{profile.cachePolicy}</div>
        </div>
        <div className="rounded-md border p-3" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
          <div className="text-xs" style={{ color: 'var(--text-muted)' }}>Tested Scope</div>
          <div className="text-sm font-semibold font-mono tabular-nums mt-1">{formatBytesBinary(profile.testedBytes)}</div>
          <div className="text-[11px]" style={{ color: 'var(--text-muted)' }}>{profile.durationSecs}s budget</div>
        </div>
      </div>

      {!showTable ? (
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          <section className="rounded-md border p-4" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
            <h2 className="text-sm font-semibold mb-2">Throughput Over Time (Simulated MiB/s)</h2>
            <EChartBox option={bwOption} ariaLabel="Simulated throughput over time chart" />
          </section>
          <section className="rounded-md border p-4" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
            <h2 className="text-sm font-semibold mb-2">Latency Distribution (µs)</h2>
            <EChartBox option={latOption} ariaLabel="Simulated latency distribution chart" />
          </section>
        </div>
      ) : (
        <section className="rounded-md border overflow-hidden" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
          <table className="w-full text-left text-xs font-mono tabular-nums">
            <thead style={{ backgroundColor: 'var(--bg-surface-alt)', color: 'var(--text-muted)' }}>
              <tr>
                <th className="px-4 py-2">Elapsed (s)</th>
                <th className="px-4 py-2">Read (MiB/s)</th>
                <th className="px-4 py-2">Write (MiB/s)</th>
              </tr>
            </thead>
            <tbody className="divide-y" style={{ borderColor: 'var(--border-subtle)' }}>
              {profile.timeSeriesMiBs.map((pt) => (
                <tr key={pt.sec}>
                  <td className="px-4 py-2">{pt.sec}s</td>
                  <td className="px-4 py-2">{pt.readMiBs.toFixed(1)}</td>
                  <td className="px-4 py-2">{pt.writeMiBs.toFixed(1)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </section>
      )}
    </div>
  );
};
