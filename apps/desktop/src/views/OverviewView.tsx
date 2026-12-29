import React from 'react';
import { AlertTriangle, CheckCircle2, Info, ShieldAlert } from 'lucide-react';
import { VerdictBadge } from '../components/Badge';
import { DeviceIcon } from '../components/DeviceIcon';
import { formatBytesBinary, formatBytesDecimal } from '../utils/format';
import type { NavSection, SyntheticDevice } from '../types/flashscope';

interface OverviewViewProps {
  devices: SyntheticDevice[];
  device: SyntheticDevice;
  onSelectDevice: (id: string) => void;
  onNavigate: (section: NavSection) => void;
}

export const OverviewView: React.FC<OverviewViewProps> = ({
  devices,
  device,
  onSelectDevice,
  onNavigate,
}) => {
  const verifiedRegionCount = device.logicalRegions.filter((r) => r.status === 'verified').length;
  const coveragePct = Math.round((verifiedRegionCount / device.logicalRegions.length) * 100);

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-lg font-semibold tracking-tight">Diagnostic Overview</h1>
          <p className="text-xs mt-0.5" style={{ color: 'var(--text-muted)' }}>
            Synthetic summary of the selected target and simulated fleet inventory.
          </p>
        </div>
        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={() => onNavigate('devices')}
            className="px-3 py-1.5 rounded text-xs font-medium border"
            style={{ borderColor: 'var(--border-strong)', backgroundColor: 'var(--bg-surface)' }}
          >
            Inspect Topology
          </button>
          <button
            type="button"
            onClick={() => onNavigate('verify')}
            className="px-3 py-1.5 rounded text-xs font-medium text-white"
            style={{ backgroundColor: 'var(--accent-primary)' }}
          >
            Open Verification
          </button>
        </div>
      </div>

      {/* Strongest finding banner */}
      <section
        aria-label="Strongest diagnostic finding"
        className="rounded-md border p-4 flex items-start justify-between gap-4"
        style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}
      >
        <div className="flex items-start gap-3">
          {device.strongestVerdict === 'unsafe' ? (
            <ShieldAlert className="w-5 h-5 shrink-0 mt-0.5" style={{ color: 'var(--status-unsafe)' }} />
          ) : device.strongestVerdict === 'attention' ? (
            <AlertTriangle className="w-5 h-5 shrink-0 mt-0.5" style={{ color: 'var(--status-warning)' }} />
          ) : device.strongestVerdict === 'passed_scope' ? (
            <CheckCircle2 className="w-5 h-5 shrink-0 mt-0.5" style={{ color: 'var(--status-verified)' }} />
          ) : (
            <Info className="w-5 h-5 shrink-0 mt-0.5" style={{ color: 'var(--status-unknown)' }} />
          )}
          <div>
            <div className="flex items-center gap-2">
              <DeviceIcon device={device} className="w-4 h-4 shrink-0" />
              <span className="text-sm font-semibold">{device.name}</span>
              <VerdictBadge verdict={device.strongestVerdict} />
              <span className="text-[11px] font-mono px-1.5 py-0.5 rounded border" style={{ borderColor: 'var(--border-subtle)', color: 'var(--text-muted)' }}>
                {device.syntheticBadge}
              </span>
            </div>
            <p className="text-sm mt-1" style={{ color: 'var(--text-secondary)' }}>
              {device.strongestSummaryText}
            </p>
          </div>
        </div>
        <div className="text-right shrink-0 font-mono tabular-nums text-xs">
          <div style={{ color: 'var(--text-muted)' }}>Reported Capacity</div>
          <div className="font-semibold text-sm">{formatBytesDecimal(device.reportedBytes)}</div>
          <div style={{ color: 'var(--text-muted)' }}>{formatBytesBinary(device.reportedBytes)}</div>
        </div>
      </section>

      {/* Key metrics grid */}
      <div className="grid grid-cols-1 md:grid-cols-4 gap-3">
        <div className="rounded-md border p-3" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
          <div className="text-xs" style={{ color: 'var(--text-muted)' }}>Transport & Speed</div>
          <div className="text-sm font-semibold mt-1">{device.transport}</div>
          <div className="text-xs font-mono mt-0.5" style={{ color: 'var(--text-secondary)' }}>
            {device.negotiatedSpeed ?? 'Speed unknown'}
          </div>
        </div>
        <div className="rounded-md border p-3" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
          <div className="text-xs" style={{ color: 'var(--text-muted)' }}>Prior Verification Coverage</div>
          <div className="text-sm font-semibold font-mono tabular-nums mt-1">{coveragePct}% of 1 GiB sample</div>
          <div className="text-xs mt-0.5" style={{ color: 'var(--text-secondary)' }}>
            Remaining capacity stays unknown
          </div>
        </div>
        <div className="rounded-md border p-3" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
          <div className="text-xs" style={{ color: 'var(--text-muted)' }}>SMART Telemetry</div>
          <div className="text-sm font-semibold mt-1">{device.health.protocol}</div>
          <div className="text-xs mt-0.5" style={{ color: 'var(--text-secondary)' }}>
            {device.capabilities.smartTelemetry}
          </div>
        </div>
        <div className="rounded-md border p-3" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
          <div className="text-xs" style={{ color: 'var(--text-muted)' }}>S2 Write Policy</div>
          <div
            className="text-sm font-semibold mt-1"
            style={{ color: device.s2Eligible ? 'var(--status-verified)' : 'var(--status-warning)' }}
          >
            {device.s2Eligible ? 'Eligible (Disposable)' : 'Refused by Policy'}
          </div>
          <div className="text-xs mt-0.5 truncate" style={{ color: 'var(--text-secondary)' }}>
            {device.capabilities.verifyWrite}
          </div>
        </div>
      </div>

      {/* Warnings & Capabilities */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        <section className="rounded-md border p-4" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
          <h2 className="text-sm font-semibold mb-2">Outstanding Warnings & Policy Gates</h2>
          {device.s2BlockReasons.length === 0 && device.health.warnings.length === 0 ? (
            <p className="text-xs" style={{ color: 'var(--text-muted)' }}>
              No outstanding policy blocks or SMART warnings on this simulated target.
            </p>
          ) : (
            <ul className="space-y-1.5 text-xs">
              {device.s2BlockReasons.map((r) => (
                <li key={r} className="flex items-start gap-2" style={{ color: 'var(--status-warning)' }}>
                  <span>•</span>
                  <span>{r}</span>
                </li>
              ))}
              {device.health.warnings.map((w) => (
                <li key={w} className="flex items-start gap-2" style={{ color: 'var(--status-unsafe)' }}>
                  <span>•</span>
                  <span>{w}</span>
                </li>
              ))}
            </ul>
          )}
        </section>

        <section className="rounded-md border p-4" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
          <h2 className="text-sm font-semibold mb-2">Diagnostic Capabilities</h2>
          <dl className="grid grid-cols-2 gap-2 text-xs">
            <dt style={{ color: 'var(--text-muted)' }}>Topology (S0)</dt>
            <dd className="font-mono">{device.capabilities.inspectTopology}</dd>
            <dt style={{ color: 'var(--text-muted)' }}>SMART (S1)</dt>
            <dd className="font-mono">{device.capabilities.smartTelemetry}</dd>
            <dt style={{ color: 'var(--text-muted)' }}>Verify (S2)</dt>
            <dd className="font-mono">{device.capabilities.verifyWrite}</dd>
            <dt style={{ color: 'var(--text-muted)' }}>Benchmark</dt>
            <dd className="font-mono">{device.capabilities.benchmarkRead}</dd>
          </dl>
        </section>
      </div>

      {/* Synthetic inventory table */}
      <section className="rounded-md border overflow-hidden" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
        <div className="px-4 py-2.5 border-b flex items-center justify-between" style={{ borderColor: 'var(--border-subtle)' }}>
          <h2 className="text-sm font-semibold">Simulated Device Inventory ({devices.length})</h2>
          <span className="text-[11px]" style={{ color: 'var(--text-muted)' }}>Click any row to inspect</span>
        </div>
        <div className="overflow-x-auto">
          <table className="w-full text-left text-xs">
            <thead style={{ backgroundColor: 'var(--bg-surface-alt)', color: 'var(--text-muted)' }}>
              <tr>
                <th className="px-4 py-2 font-medium">Device</th>
                <th className="px-4 py-2 font-medium">OS</th>
                <th className="px-4 py-2 font-medium">Transport</th>
                <th className="px-4 py-2 font-medium">Capacity</th>
                <th className="px-4 py-2 font-medium">Verdict</th>
              </tr>
            </thead>
            <tbody className="divide-y" style={{ borderColor: 'var(--border-subtle)' }}>
              {devices.map((d) => (
                <tr
                  key={d.id}
                  onClick={() => onSelectDevice(d.id)}
                  className="cursor-pointer hover:opacity-90"
                  style={{
                    backgroundColor: d.id === device.id ? 'var(--accent-primary-soft)' : 'transparent',
                  }}
                >
                  <td className="px-4 py-2 font-medium">
                    <span className="inline-flex items-center gap-2">
                      <DeviceIcon device={d} className="w-3.5 h-3.5 shrink-0" />
                      <span>{d.name}</span>
                    </span>
                  </td>
                  <td className="px-4 py-2 font-mono">{d.platform}</td>
                  <td className="px-4 py-2">{d.transport}</td>
                  <td className="px-4 py-2 font-mono tabular-nums">{formatBytesDecimal(d.reportedBytes)}</td>
                  <td className="px-4 py-2">
                    <VerdictBadge verdict={d.strongestVerdict} />
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>
    </div>
  );
};
