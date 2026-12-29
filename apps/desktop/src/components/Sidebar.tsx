import React from 'react';
import {
  Activity,
  Archive,
  FileJson,
  Gauge,
  HardDrive,
  History,
  LayoutDashboard,
  Settings,
  ShieldCheck,
} from 'lucide-react';
import type { NavSection } from '../types/flashscope';

interface SidebarProps {
  active: NavSection;
  onSelect: (section: NavSection) => void;
}

const NAV_ITEMS: { id: NavSection; label: string; icon: React.ComponentType<{ className?: string }> }[] = [
  { id: 'overview', label: 'Overview', icon: LayoutDashboard },
  { id: 'devices', label: 'Devices', icon: HardDrive },
  { id: 'health', label: 'Health', icon: Activity },
  { id: 'verify', label: 'Verify', icon: ShieldCheck },
  { id: 'benchmark', label: 'Benchmark', icon: Gauge },
  { id: 'retention', label: 'Retention', icon: Archive },
  { id: 'history', label: 'History', icon: History },
  { id: 'reports', label: 'Reports', icon: FileJson },
  { id: 'settings', label: 'Settings', icon: Settings },
];

export const Sidebar: React.FC<SidebarProps> = ({ active, onSelect }) => {
  return (
    <aside
      aria-label="Primary Navigation"
      className="w-56 shrink-0 flex flex-col border-r select-none"
      style={{
        backgroundColor: 'var(--bg-sidebar)',
        borderColor: 'var(--border-subtle)',
      }}
    >
      <div className="px-4 py-3.5 border-b" style={{ borderColor: 'var(--border-subtle)' }}>
        <div className="flex items-center gap-2">
          <HardDrive className="w-5 h-5" style={{ color: 'var(--accent-primary)' }} aria-hidden="true" />
          <span className="font-semibold text-sm tracking-tight">FlashScope</span>
        </div>
        <div className="text-[11px] mt-0.5 font-mono" style={{ color: 'var(--text-muted)' }}>
          v0.1.0-dev · Offline Sim
        </div>
      </div>

      <nav className="flex-1 p-2 space-y-0.5 overflow-y-auto">
        {NAV_ITEMS.map(({ id, label, icon: Icon }) => {
          const isActive = active === id;
          return (
            <button
              key={id}
              type="button"
              onClick={() => onSelect(id)}
              aria-current={isActive ? 'page' : undefined}
              className="w-full flex items-center gap-2.5 px-3 py-2 rounded text-left text-sm transition-colors"
              style={{
                backgroundColor: isActive ? 'var(--accent-primary-soft)' : 'transparent',
                color: isActive ? 'var(--accent-primary)' : 'var(--text-secondary)',
                fontWeight: isActive ? 600 : 500,
              }}
            >
              <Icon className="w-4 h-4 shrink-0" aria-hidden="true" />
              <span>{label}</span>
            </button>
          );
        })}
      </nav>

      <div
        className="p-3 border-t text-[11px] leading-snug"
        style={{ borderColor: 'var(--border-subtle)', color: 'var(--text-muted)' }}
      >
        Offline diagnostic simulator. No physical drives or OS handles are accessed.
      </div>
    </aside>
  );
};
