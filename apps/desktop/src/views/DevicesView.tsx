import React, { useState } from 'react';
import { ChevronDown, ChevronRight, GitCompare, Lock, ShieldCheck } from 'lucide-react';
import { VerdictBadge } from '../components/Badge';
import { DeviceIcon } from '../components/DeviceIcon';
import { formatBytesBinary, formatBytesDecimal } from '../utils/format';
import type { SyntheticDevice, TopologyNode, ViewMode } from '../types/flashscope';

export const DevicesView: React.FC<{
  devices?: SyntheticDevice[];
  device: SyntheticDevice;
  mode: ViewMode;
}> = ({ devices = [], device, mode }) => {
  const [selectedNodeId, setSelectedNodeId] = useState<string>(
    device.topologyNodes[0]?.id ?? '',
  );
  const [expanded, setExpanded] = useState(true);
  const [compareOpen, setCompareOpen] = useState(false);
  const [compareTargetId, setCompareTargetId] = useState<string>(
    () => devices.find((d) => d.id !== device.id)?.id ?? device.id,
  );

  const compareTarget =
    devices.find((d) => d.id === compareTargetId) ??
    devices.find((d) => d.id !== device.id) ??
    device;

  const selectedNode: TopologyNode | undefined =
    device.topologyNodes.find((n) => n.id === selectedNodeId) ?? device.topologyNodes[0];

  const relatedIds = new Set<string>();
  if (selectedNode) {
    relatedIds.add(selectedNode.id);
    selectedNode.parentIds.forEach((p) => relatedIds.add(p));
    device.topologyNodes.forEach((n) => {
      if (n.parentIds.includes(selectedNode.id)) relatedIds.add(n.id);
    });
  }

  const totalPartBytes = device.partitions.reduce((sum, p) => sum + p.sizeBytes, 0) || 1;

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-2.5">
          <DeviceIcon device={device} className="w-5 h-5 shrink-0" />
          <div>
            <h1 className="text-lg font-semibold tracking-tight">Device Explorer & Topology</h1>
            <p className="text-xs mt-0.5" style={{ color: 'var(--text-muted)' }}>
              Interactive storage graph for <span className="font-mono">{device.model}</span> ({device.syntheticBadge}).
            </p>
          </div>
        </div>
        <div className="flex items-center gap-2">
          {devices.length > 1 && (
            <button
              type="button"
              onClick={() => setCompareOpen((v) => !v)}
              aria-pressed={compareOpen}
              className="inline-flex items-center gap-1.5 text-xs px-2.5 py-1 rounded border font-medium"
              style={{
                borderColor: compareOpen ? 'var(--accent-primary)' : 'var(--border-strong)',
                backgroundColor: compareOpen ? 'var(--accent-primary-soft)' : 'var(--bg-surface)',
              }}
            >
              <GitCompare className="w-3.5 h-3.5" aria-hidden="true" />
              {compareOpen ? 'Hide Comparison' : 'Compare Devices'}
            </button>
          )}
          <span
            className="inline-flex items-center gap-1.5 text-xs px-2.5 py-1 rounded font-medium"
            style={{
              backgroundColor: device.s2Eligible ? 'var(--status-verified-soft)' : 'var(--status-warning-soft)',
              color: device.s2Eligible ? 'var(--status-verified)' : 'var(--status-warning)',
            }}
          >
            {device.s2Eligible ? <ShieldCheck className="w-3.5 h-3.5" /> : <Lock className="w-3.5 h-3.5" />}
            {device.s2Eligible ? 'S2 Eligible' : 'S2 Protected / Blocked'}
          </span>
        </div>
      </div>

      {compareOpen && devices.length > 1 && (
        <section
          aria-label="Device comparison"
          className="rounded-md border p-4 space-y-3"
          style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-strong)' }}
        >
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div>
              <h2 className="text-sm font-semibold">Side-by-Side Device Comparison (Synthetic)</h2>
              <p className="text-[11px]" style={{ color: 'var(--text-muted)' }}>
                Presents observed and simulated evidence only — no winner is declared without supporting verification evidence.
              </p>
            </div>
            <div className="flex items-center gap-2 text-xs">
              <label htmlFor="compare-device-select" style={{ color: 'var(--text-muted)' }}>
                Compare with:
              </label>
              <select
                id="compare-device-select"
                aria-label="Select comparison device"
                value={compareTarget.id}
                onChange={(e) => setCompareTargetId(e.target.value)}
                className="rounded border px-2 py-1 text-xs"
                style={{ backgroundColor: 'var(--bg-surface-alt)', borderColor: 'var(--border-strong)' }}
              >
                {devices.map((d) => (
                  <option key={d.id} value={d.id}>
                    [SIM] {d.name}
                  </option>
                ))}
              </select>
            </div>
          </div>

          <div className="overflow-x-auto">
            <table className="w-full text-left text-xs">
              <thead style={{ backgroundColor: 'var(--bg-surface-alt)', color: 'var(--text-muted)' }}>
                <tr>
                  <th className="px-3 py-2 font-medium">Dimension</th>
                  <th className="px-3 py-2 font-medium">{device.name}</th>
                  <th className="px-3 py-2 font-medium">{compareTarget.name}</th>
                </tr>
              </thead>
              <tbody className="divide-y font-mono tabular-nums" style={{ borderColor: 'var(--border-subtle)' }}>
                <tr>
                  <td className="px-3 py-2 font-sans" style={{ color: 'var(--text-muted)' }}>Connection</td>
                  <td className="px-3 py-2">{device.transport} ({device.negotiatedSpeed ?? 'Unknown'})</td>
                  <td className="px-3 py-2">{compareTarget.transport} ({compareTarget.negotiatedSpeed ?? 'Unknown'})</td>
                </tr>
                <tr>
                  <td className="px-3 py-2 font-sans" style={{ color: 'var(--text-muted)' }}>Capacity</td>
                  <td className="px-3 py-2">{formatBytesDecimal(device.reportedBytes)} ({formatBytesBinary(device.reportedBytes)})</td>
                  <td className="px-3 py-2">{formatBytesDecimal(compareTarget.reportedBytes)} ({formatBytesBinary(compareTarget.reportedBytes)})</td>
                </tr>
                <tr>
                  <td className="px-3 py-2 font-sans" style={{ color: 'var(--text-muted)' }}>Available Telemetry</td>
                  <td className="px-3 py-2">{device.health.telemetryAvailable ? `${device.health.protocol} (${device.health.attributes.length} attrs)` : 'Unavailable'}</td>
                  <td className="px-3 py-2">{compareTarget.health.telemetryAvailable ? `${compareTarget.health.protocol} (${compareTarget.health.attributes.length} attrs)` : 'Unavailable'}</td>
                </tr>
                <tr>
                  <td className="px-3 py-2 font-sans" style={{ color: 'var(--text-muted)' }}>Simulated Seq Read</td>
                  <td className="px-3 py-2">{device.capabilities.benchmarkRead}</td>
                  <td className="px-3 py-2">{compareTarget.capabilities.benchmarkRead}</td>
                </tr>
                <tr>
                  <td className="px-3 py-2 font-sans" style={{ color: 'var(--text-muted)' }}>Verification Coverage</td>
                  <td className="px-3 py-2">
                    {device.logicalRegions.filter((r) => r.status === 'verified').length}/{device.logicalRegions.length} regions
                  </td>
                  <td className="px-3 py-2">
                    {compareTarget.logicalRegions.filter((r) => r.status === 'verified').length}/{compareTarget.logicalRegions.length} regions
                  </td>
                </tr>
                <tr>
                  <td className="px-3 py-2 font-sans" style={{ color: 'var(--text-muted)' }}>Integrity Findings</td>
                  <td className="px-3 py-2"><VerdictBadge verdict={device.strongestVerdict} /></td>
                  <td className="px-3 py-2"><VerdictBadge verdict={compareTarget.strongestVerdict} /></td>
                </tr>
                <tr>
                  <td className="px-3 py-2 font-sans" style={{ color: 'var(--text-muted)' }}>Recommended Workloads</td>
                  <td className="px-3 py-2 font-sans">{device.s2Eligible ? 'S1 read-only + S2 expendable verify' : 'S0/S1 read-only inspection only'}</td>
                  <td className="px-3 py-2 font-sans">{compareTarget.s2Eligible ? 'S1 read-only + S2 expendable verify' : 'S0/S1 read-only inspection only'}</td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>
      )}

      {/* Partition layout bar */}
      <section className="rounded-md border p-4" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
        <div className="flex items-center justify-between mb-2">
          <h2 className="text-sm font-semibold">Partition & Container Layout</h2>
          <span className="text-xs font-mono tabular-nums" style={{ color: 'var(--text-muted)' }}>
            {formatBytesDecimal(device.reportedBytes)} ({formatBytesBinary(device.reportedBytes)})
          </span>
        </div>
        <div className="flex h-7 w-full rounded overflow-hidden border" style={{ borderColor: 'var(--border-strong)' }}>
          {device.partitions.map((p, idx) => {
            const pct = Math.max(4, (p.sizeBytes / totalPartBytes) * 100);
            const isProtected = p.role !== 'data';
            return (
              <div
                key={p.id}
                title={`${p.label} (${p.filesystem}) — ${formatBytesDecimal(p.sizeBytes)}`}
                style={{
                  width: `${pct}%`,
                  backgroundColor: isProtected
                    ? 'var(--status-warning-soft)'
                    : idx % 2 === 0
                      ? 'var(--accent-primary-soft)'
                      : 'var(--status-verified-soft)',
                  borderRight: '1px solid var(--border-subtle)',
                }}
                className="px-2 flex items-center text-[11px] font-mono truncate"
              >
                {p.label}
              </div>
            );
          })}
        </div>
      </section>

      {/* Interactive Topology Graph + Inspector */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-4">
        <section className="lg:col-span-2 rounded-md border p-4" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
          <div className="flex items-center justify-between mb-3">
            <button
              type="button"
              onClick={() => setExpanded((v) => !v)}
              className="inline-flex items-center gap-1.5 text-sm font-semibold"
            >
              {expanded ? <ChevronDown className="w-4 h-4" /> : <ChevronRight className="w-4 h-4" />}
              Interactive Topology Graph (Click node to highlight relationships)
            </button>
          </div>

          {expanded && (
            <div className="space-y-2">
              {device.topologyNodes.map((node) => {
                const isSelected = selectedNode?.id === node.id;
                const isRelated = relatedIds.has(node.id);
                return (
                  <button
                    key={node.id}
                    type="button"
                    onClick={() => setSelectedNodeId(node.id)}
                    className="w-full text-left px-3 py-2 rounded border flex items-center justify-between gap-3 transition-colors"
                    style={{
                      backgroundColor: isSelected
                        ? 'var(--accent-primary-soft)'
                        : isRelated
                          ? 'var(--bg-surface-alt)'
                          : 'transparent',
                      borderColor: isSelected ? 'var(--accent-primary)' : 'var(--border-subtle)',
                      opacity: selectedNode && !isRelated ? 0.65 : 1,
                    }}
                  >
                    <div>
                      <div className="flex items-center gap-2">
                        <span className="text-[10px] uppercase font-mono px-1.5 py-0.5 rounded" style={{ backgroundColor: 'var(--bg-surface-alt)', color: 'var(--text-muted)' }}>
                          {node.kind.replace('_', ' ')}
                        </span>
                        <span className="text-xs font-semibold">{node.label}</span>
                      </div>
                      <div className="text-xs mt-0.5 font-mono" style={{ color: 'var(--text-secondary)' }}>
                        {node.detail}
                      </div>
                    </div>
                    {node.protectedReason && (
                      <span className="text-[11px] px-2 py-0.5 rounded" style={{ color: 'var(--status-warning)', backgroundColor: 'var(--status-warning-soft)' }}>
                        {node.protectedReason}
                      </span>
                    )}
                  </button>
                );
              })}
            </div>
          )}
        </section>

        <section className="rounded-md border p-4 space-y-3" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
          <h2 className="text-sm font-semibold">Hardware & Volume Details</h2>
          <dl className="space-y-1.5 text-xs">
            <div className="flex justify-between gap-2">
              <dt style={{ color: 'var(--text-muted)' }}>Platform</dt>
              <dd className="font-mono">{device.platform}</dd>
            </div>
            <div className="flex justify-between gap-2">
              <dt style={{ color: 'var(--text-muted)' }}>Filesystem</dt>
              <dd className="font-mono">{device.filesystem}</dd>
            </div>
            <div className="flex justify-between gap-2">
              <dt style={{ color: 'var(--text-muted)' }}>Mount Point</dt>
              <dd className="font-mono">{device.mountPath ?? 'Unmounted'}</dd>
            </div>
            <div className="flex justify-between gap-2">
              <dt style={{ color: 'var(--text-muted)' }}>Negotiated Speed</dt>
              <dd className="font-mono">{device.negotiatedSpeed ?? 'Unknown'}</dd>
            </div>
            <div className="flex justify-between gap-2">
              <dt style={{ color: 'var(--text-muted)' }}>Serial</dt>
              <dd className="font-mono">{device.hardwareIds.serial ?? 'Absent'}</dd>
            </div>
            {mode === 'expert' && (
              <>
                <div className="flex justify-between gap-2">
                  <dt style={{ color: 'var(--text-muted)' }}>WWN / EUI</dt>
                  <dd className="font-mono">{device.hardwareIds.wwn ?? 'None'}</dd>
                </div>
                <div className="flex justify-between gap-2">
                  <dt style={{ color: 'var(--text-muted)' }}>Session / Gen</dt>
                  <dd className="font-mono">
                    {device.hardwareIds.sessionId} (g{device.hardwareIds.generation})
                  </dd>
                </div>
              </>
            )}
          </dl>

          {selectedNode && (
            <div className="pt-3 border-t text-xs" style={{ borderColor: 'var(--border-subtle)' }}>
              <div className="font-semibold mb-1">Selected Node: {selectedNode.label}</div>
              <div style={{ color: 'var(--text-secondary)' }}>
                Parents: {selectedNode.parentIds.length > 0 ? selectedNode.parentIds.join(', ') : 'Root connection'}
              </div>
            </div>
          )}
        </section>
      </div>
    </div>
  );
};
