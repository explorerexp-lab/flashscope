import React from 'react';
import type { ThemePreference, ViewMode } from '../types/flashscope';

export const SettingsView: React.FC<{
  theme: ThemePreference;
  onChangeTheme: (t: ThemePreference) => void;
  mode: ViewMode;
  onChangeMode: (m: ViewMode) => void;
}> = ({ theme, onChangeTheme, mode, onChangeMode }) => (
  <div className="space-y-4 max-w-2xl">
    <div>
      <h1 className="text-lg font-semibold tracking-tight">Settings</h1>
      <p className="text-xs mt-0.5" style={{ color: 'var(--text-muted)' }}>
        Display, accessibility, and simulation preferences.
      </p>
    </div>

    <section className="rounded-md border p-4 space-y-4" style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-subtle)' }}>
      <div className="flex items-center justify-between">
        <div>
          <div className="text-sm font-medium">Appearance Theme</div>
          <div className="text-xs" style={{ color: 'var(--text-muted)' }}>Follow system preference or lock light/dark mode.</div>
        </div>
        <select
          aria-label="Theme preference"
          value={theme}
          onChange={(e) => onChangeTheme(e.target.value as ThemePreference)}
          className="rounded border px-2.5 py-1 text-xs"
          style={{ backgroundColor: 'var(--bg-surface-alt)', borderColor: 'var(--border-strong)' }}
        >
          <option value="system">System</option>
          <option value="light">Light</option>
          <option value="dark">Dark</option>
        </select>
      </div>

      <div className="flex items-center justify-between pt-3 border-t" style={{ borderColor: 'var(--border-subtle)' }}>
        <div>
          <div className="text-sm font-medium">Default Detail Mode</div>
          <div className="text-xs" style={{ color: 'var(--text-muted)' }}>Standard shows plain language; Expert expands raw attributes and IDs.</div>
        </div>
        <select
          aria-label="Default detail mode"
          value={mode}
          onChange={(e) => onChangeMode(e.target.value as ViewMode)}
          className="rounded border px-2.5 py-1 text-xs"
          style={{ backgroundColor: 'var(--bg-surface-alt)', borderColor: 'var(--border-strong)' }}
        >
          <option value="standard">Standard</option>
          <option value="expert">Expert</option>
        </select>
      </div>
    </section>
  </div>
);
