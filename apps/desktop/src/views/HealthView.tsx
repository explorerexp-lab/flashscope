import React from 'react';
import { AlertTriangle, HelpCircle } from 'lucide-react';
import type { SyntheticDevice, ViewMode } from '../types/flashscope';

export const HealthView: React.FC<{
  device: SyntheticDevice;
  mode: ViewMode;
}> = ({ device, mode }) => {
  const { health } = device;

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-lg font-semibold tracking-tight">SMART & Device Health Monitor</h1>
          <p className="text-xs mt-0.5" style={{ color: 'var(--text-muted)' }}>
            Protocol: <span className="font-mono font-semibold">{health.protocol}</span> · Mode:{' '}
            <span className="font-semibold uppercase">{mode}</span> · {device.syntheticBadge}
          </p>
        </div>
      </div>

      {/* Standard mode plain-language summary */}
      <section
        className="rounded-md border p-4"
        style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}
      >
        <div className="flex items-start gap-3">
          {!health.telemetryAvailable ? (
            <HelpCircle className="w-5 h-5 shrink-0 mt-0.5" style={{ color: 'var(--status-unknown)' }} />
          ) : health.warnings.length > 0 ? (
            <AlertTriangle className="w-5 h-5 shrink-0 mt-0.5" style={{ color: 'var(--status-warning)' }} />
          ) : (
            <HelpCircle className="w-5 h-5 shrink-0 mt-0.5" style={{ color: 'var(--status-verified)' }} />
          )}
          <div className="space-y-2">
            <h2 className="text-sm font-semibold">
              {health.telemetryAvailable ? 'Telemetry Assessment' : 'Telemetry Unavailable'}
            </h2>
            <p className="text-sm" style={{ color: 'var(--text-secondary)' }}>
              {health.plainSummary}
            </p>
            {health.unavailableReason && (
              <p className="text-xs font-mono" style={{ color: 'var(--text-muted)' }}>
                Reason: {health.unavailableReason}
              </p>
            )}
          </div>
        </div>
      </section>

      {/* Honest telemetry cards (never fabricate missing values) */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
        <div className="rounded-md border p-3" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
          <div className="text-xs" style={{ color: 'var(--text-muted)' }}>Temperature</div>
          <div className="text-base font-semibold font-mono tabular-nums mt-1">
            {health.temperatureCelsius !== null ? `${health.temperatureCelsius} °C` : 'Unavailable'}
          </div>
        </div>
        <div className="rounded-md border p-3" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
          <div className="text-xs" style={{ color: 'var(--text-muted)' }}>Reported Wear Used</div>
          <div className="text-base font-semibold font-mono tabular-nums mt-1">
            {health.wearUsedPercent !== null ? `${health.wearUsedPercent}% used` : 'Not Reported'}
          </div>
          <div className="text-[11px] mt-0.5" style={{ color: 'var(--text-muted)' }}>
            Remaining-life % is never fabricated
          </div>
        </div>
        <div className="rounded-md border p-3" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
          <div className="text-xs" style={{ color: 'var(--text-muted)' }}>Power-On Hours</div>
          <div className="text-base font-semibold font-mono tabular-nums mt-1">
            {health.powerOnHours !== null ? `${health.powerOnHours.toLocaleString()} h` : 'Unavailable'}
          </div>
        </div>
      </div>

      {/* Recommended next steps */}
      <section className="rounded-md border p-4" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
        <h2 className="text-sm font-semibold mb-2">Recommended Next Steps</h2>
        <ul className="space-y-1 text-xs" style={{ color: 'var(--text-secondary)' }}>
          {health.nextSteps.map((step) => (
            <li key={step}>• {step}</li>
          ))}
        </ul>
      </section>

      {/* Expert mode: raw attributes, provenance, historical errors, unsupported fields */}
      {mode === 'expert' && (
        <div className="space-y-4">
          <section className="rounded-md border overflow-hidden" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
            <div className="px-4 py-2.5 border-b" style={{ borderColor: 'var(--border-subtle)' }}>
              <h2 className="text-sm font-semibold">
                Raw {health.protocol} Attributes & Provenance
              </h2>
            </div>
            {health.attributes.length === 0 ? (
              <div className="p-4 text-xs" style={{ color: 'var(--text-muted)' }}>
                No raw attributes exposed by this device/protocol.
              </div>
            ) : (
              <div className="overflow-x-auto">
                <table className="w-full text-left text-xs">
                  <thead style={{ backgroundColor: 'var(--bg-surface-alt)', color: 'var(--text-muted)' }}>
                    <tr>
                      <th className="px-3 py-2 font-medium">ID</th>
                      <th className="px-3 py-2 font-medium">Attribute</th>
                      <th className="px-3 py-2 font-medium">Value</th>
                      <th className="px-3 py-2 font-medium">Threshold</th>
                      <th className="px-3 py-2 font-medium">Raw</th>
                      <th className="px-3 py-2 font-medium">Unit</th>
                      <th className="px-3 py-2 font-medium">Provenance</th>
                    </tr>
                  </thead>
                  <tbody className="divide-y font-mono tabular-nums" style={{ borderColor: 'var(--border-subtle)' }}>
                    {health.attributes.map((attr) => (
                      <tr key={String(attr.id)}>
                        <td className="px-3 py-2">{attr.id}</td>
                        <td className="px-3 py-2 font-sans font-medium">{attr.name}</td>
                        <td className="px-3 py-2">{attr.value}</td>
                        <td className="px-3 py-2">{attr.threshold ?? '—'}</td>
                        <td className="px-3 py-2">{attr.rawValue}</td>
                        <td className="px-3 py-2 font-sans">{attr.unit}</td>
                        <td className="px-3 py-2" style={{ color: 'var(--text-muted)' }}>{attr.provenance}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
          </section>

          <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
            <section className="rounded-md border p-4" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
              <h2 className="text-sm font-semibold mb-2">Historical Error Log</h2>
              {health.historicalErrors.length === 0 ? (
                <p className="text-xs" style={{ color: 'var(--text-muted)' }}>No historical error log entries.</p>
              ) : (
                <ul className="space-y-1 text-xs font-mono" style={{ color: 'var(--status-warning)' }}>
                  {health.historicalErrors.map((e) => (
                    <li key={e}>{e}</li>
                  ))}
                </ul>
              )}
            </section>
            <section className="rounded-md border p-4" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
              <h2 className="text-sm font-semibold mb-2">Unsupported / Unavailable Fields</h2>
              {health.unsupportedFields.length === 0 ? (
                <p className="text-xs" style={{ color: 'var(--text-muted)' }}>All expected protocol fields present.</p>
              ) : (
                <ul className="space-y-1 text-xs" style={{ color: 'var(--text-muted)' }}>
                  {health.unsupportedFields.map((f) => (
                    <li key={f}>• {f}</li>
                  ))}
                </ul>
              )}
            </section>
          </div>
        </div>
      )}
    </div>
  );
};
