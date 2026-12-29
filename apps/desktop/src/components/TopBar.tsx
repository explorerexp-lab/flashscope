import React from 'react';
import { HelpCircle, Monitor, Moon, Sun } from 'lucide-react';
import { SimulationBadge } from './Badge';
import type {
  SimulatedJobState,
  SyntheticDevice,
  ThemePreference,
  ViewMode,
} from '../types/flashscope';

interface TopBarProps {
  devices: SyntheticDevice[];
  selectedDeviceId: string;
  onSelectDevice: (id: string) => void;
  mode: ViewMode;
  onToggleMode: (mode: ViewMode) => void;
  theme: ThemePreference;
  onChangeTheme: (theme: ThemePreference) => void;
  job: SimulatedJobState;
  onOpenHelp: () => void;
}

export const TopBar: React.FC<TopBarProps> = ({
  devices,
  selectedDeviceId,
  onSelectDevice,
  mode,
  onToggleMode,
  theme,
  onChangeTheme,
  job,
  onOpenHelp,
}) => {
  return (
    <header
      className="h-14 shrink-0 px-4 border-b flex items-center justify-between gap-3"
      style={{
        backgroundColor: 'var(--bg-surface)',
        borderColor: 'var(--border-subtle)',
      }}
    >
      <div className="flex items-center gap-3 min-w-0">
        <label htmlFor="device-selector" className="text-xs font-medium shrink-0" style={{ color: 'var(--text-muted)' }}>
          Target:
        </label>
        <select
          id="device-selector"
          aria-label="Select synthetic device"
          value={selectedDeviceId}
          onChange={(e) => onSelectDevice(e.target.value)}
          className="text-sm rounded px-2.5 py-1.5 border max-w-xs truncate"
          style={{
            backgroundColor: 'var(--bg-surface-alt)',
            borderColor: 'var(--border-strong)',
            color: 'var(--text-primary)',
          }}
        >
          {devices.map((d) => (
            <option key={d.id} value={d.id}>
              [SIM] {d.name}
            </option>
          ))}
        </select>

        <SimulationBadge />

        {job.phase !== 'idle' && (
          <span
            className="text-xs font-mono tabular-nums px-2 py-1 rounded border"
            style={{
              backgroundColor: 'var(--accent-primary-soft)',
              borderColor: 'var(--accent-primary)',
              color: 'var(--accent-primary)',
            }}
          >
            Job: {job.phase.toUpperCase()} ({job.progressPercent}%)
          </span>
        )}
      </div>

      <div className="flex items-center gap-2 shrink-0">
        <div
          role="group"
          aria-label="Detail mode"
          className="inline-flex rounded border p-0.5"
          style={{ borderColor: 'var(--border-subtle)', backgroundColor: 'var(--bg-surface-alt)' }}
        >
          <button
            type="button"
            onClick={() => onToggleMode('standard')}
            aria-pressed={mode === 'standard'}
            className="px-2.5 py-1 text-xs rounded font-medium"
            style={{
              backgroundColor: mode === 'standard' ? 'var(--bg-surface)' : 'transparent',
              color: mode === 'standard' ? 'var(--text-primary)' : 'var(--text-muted)',
            }}
          >
            Standard
          </button>
          <button
            type="button"
            onClick={() => onToggleMode('expert')}
            aria-pressed={mode === 'expert'}
            className="px-2.5 py-1 text-xs rounded font-medium"
            style={{
              backgroundColor: mode === 'expert' ? 'var(--bg-surface)' : 'transparent',
              color: mode === 'expert' ? 'var(--text-primary)' : 'var(--text-muted)',
            }}
          >
            Expert
          </button>
        </div>

        <div
          role="group"
          aria-label="Theme selector"
          className="inline-flex rounded border p-0.5"
          style={{ borderColor: 'var(--border-subtle)', backgroundColor: 'var(--bg-surface-alt)' }}
        >
          {(
            [
              { id: 'system', label: 'System theme', icon: Monitor },
              { id: 'light', label: 'Light theme', icon: Sun },
              { id: 'dark', label: 'Dark theme', icon: Moon },
            ] as const
          ).map(({ id, label, icon: Icon }) => (
            <button
              key={id}
              type="button"
              aria-label={label}
              aria-pressed={theme === id}
              onClick={() => onChangeTheme(id)}
              className="p-1.5 rounded"
              style={{
                backgroundColor: theme === id ? 'var(--bg-surface)' : 'transparent',
                color: theme === id ? 'var(--accent-primary)' : 'var(--text-muted)',
              }}
            >
              <Icon className="w-3.5 h-3.5" aria-hidden="true" />
            </button>
          ))}
        </div>

        <button
          type="button"
          aria-label="Contextual help"
          onClick={onOpenHelp}
          className="p-1.5 rounded border"
          style={{
            borderColor: 'var(--border-subtle)',
            backgroundColor: 'var(--bg-surface-alt)',
            color: 'var(--text-secondary)',
          }}
        >
          <HelpCircle className="w-4 h-4" aria-hidden="true" />
        </button>
      </div>
    </header>
  );
};
