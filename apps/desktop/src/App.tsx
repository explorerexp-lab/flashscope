import React, { Suspense, lazy, useCallback, useEffect, useState } from 'react';
import { HelpModal } from './components/HelpModal';
import { Sidebar } from './components/Sidebar';
import { TopBar } from './components/TopBar';
import { SYNTHETIC_DEVICES } from './data/syntheticDevices';
import { listSyntheticDevices } from './services/desktopBridge';
import type {
  NavSection,
  SimulatedJobState,
  SyntheticDevice,
  ThemePreference,
  ViewMode,
} from './types/flashscope';
import { OverviewView } from './views/OverviewView';

const DevicesView = lazy(() =>
  import('./views/DevicesView').then((m) => ({ default: m.DevicesView })),
);
const HealthView = lazy(() =>
  import('./views/HealthView').then((m) => ({ default: m.HealthView })),
);
const VerifyView = lazy(() =>
  import('./views/VerifyView').then((m) => ({ default: m.VerifyView })),
);
const BenchmarkView = lazy(() =>
  import('./views/BenchmarkView').then((m) => ({ default: m.BenchmarkView })),
);
const RetentionView = lazy(() =>
  import('./views/RetentionView').then((m) => ({ default: m.RetentionView })),
);
const HistoryView = lazy(() =>
  import('./views/HistoryView').then((m) => ({ default: m.HistoryView })),
);
const ReportsView = lazy(() =>
  import('./views/ReportsView').then((m) => ({ default: m.ReportsView })),
);
const SettingsView = lazy(() =>
  import('./views/SettingsView').then((m) => ({ default: m.SettingsView })),
);

const NAV_ORDER: NavSection[] = [
  'overview',
  'devices',
  'health',
  'verify',
  'benchmark',
  'retention',
  'history',
  'reports',
  'settings',
];

export const App: React.FC = () => {
  const [devices, setDevices] = useState<SyntheticDevice[]>(SYNTHETIC_DEVICES);
  const [selectedDeviceId, setSelectedDeviceId] = useState<string>(SYNTHETIC_DEVICES[0].id);
  const [section, setSection] = useState<NavSection>('overview');
  const [mode, setMode] = useState<ViewMode>('standard');
  const [theme, setTheme] = useState<ThemePreference>('system');
  const [helpOpen, setHelpOpen] = useState<boolean>(false);
  const [job, setJob] = useState<SimulatedJobState>({
    jobId: 'none',
    deviceId: SYNTHETIC_DEVICES[0].id,
    phase: 'idle',
    plannedBytes: 0,
    verifiedBytes: 0,
    mismatchBytes: 0,
    findings: [],
    terminalState: null,
    verdict: null,
    progressPercent: 0,
  });

  useEffect(() => {
    listSyntheticDevices().then(setDevices);
  }, []);

  useEffect(() => {
    const mq =
      typeof window !== 'undefined' && typeof window.matchMedia === 'function'
        ? window.matchMedia('(prefers-color-scheme: dark)')
        : null;

    const applyTheme = () => {
      const resolved = theme === 'system' ? (mq?.matches ? 'dark' : 'light') : theme;
      document.documentElement.setAttribute('data-theme', resolved);
    };

    applyTheme();
    if (theme === 'system' && mq && typeof mq.addEventListener === 'function') {
      mq.addEventListener('change', applyTheme);
      return () => mq.removeEventListener('change', applyTheme);
    }
    return undefined;
  }, [theme]);

  const currentDevice =
    devices.find((d) => d.id === selectedDeviceId) ?? devices[0];

  const handleSelectDevice = useCallback(
    (id: string) => {
      if (job.phase === 'running' || job.phase === 'draining') return;
      setSelectedDeviceId(id);
      setJob({
        jobId: 'none',
        deviceId: id,
        phase: 'idle',
        plannedBytes: 0,
        verifiedBytes: 0,
        mismatchBytes: 0,
        findings: [],
        terminalState: null,
        verdict: null,
        progressPercent: 0,
      });
    },
    [job.phase],
  );

  useEffect(() => {
    const onKeyDown = (ev: KeyboardEvent) => {
      const target = ev.target as HTMLElement | null;
      const tag = target?.tagName?.toLowerCase();
      if (tag === 'input' || tag === 'textarea' || tag === 'select' || target?.isContentEditable) {
        return;
      }
      if (ev.metaKey || ev.ctrlKey || ev.altKey) return;

      if (ev.key === 'Escape' && helpOpen) {
        setHelpOpen(false);
        return;
      }
      if (ev.key === '?') {
        ev.preventDefault();
        setHelpOpen((v) => !v);
        return;
      }
      if (ev.key === ',') {
        ev.preventDefault();
        setSection('settings');
        return;
      }
      if (ev.key.toLowerCase() === 'e') {
        setMode((m) => (m === 'standard' ? 'expert' : 'standard'));
        return;
      }
      if (ev.key >= '1' && ev.key <= '9') {
        const nextSection = NAV_ORDER[Number(ev.key) - 1];
        if (nextSection) setSection(nextSection);
        return;
      }
      if (ev.key === '[' || ev.key === ']') {
        const idx = devices.findIndex((d) => d.id === currentDevice.id);
        if (idx >= 0 && devices.length > 0) {
          const nextIdx =
            ev.key === ']'
              ? (idx + 1) % devices.length
              : (idx - 1 + devices.length) % devices.length;
          handleSelectDevice(devices[nextIdx].id);
        }
      }
    };

    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [devices, currentDevice.id, handleSelectDevice, helpOpen]);

  return (
    <div className="h-screen w-screen flex overflow-hidden">
      <Sidebar active={section} onSelect={setSection} />
      <div className="flex-1 flex flex-col min-w-0">
        <TopBar
          devices={devices}
          selectedDeviceId={currentDevice.id}
          onSelectDevice={handleSelectDevice}
          mode={mode}
          onToggleMode={setMode}
          theme={theme}
          onChangeTheme={setTheme}
          job={job}
          onOpenHelp={() => setHelpOpen(true)}
        />
        <main className="flex-1 overflow-y-auto p-5">
          <Suspense
            fallback={
              <div className="text-xs py-6" style={{ color: 'var(--text-muted)' }}>
                Loading workspace…
              </div>
            }
          >
            {section === 'overview' && (
              <OverviewView
                devices={devices}
                device={currentDevice}
                onSelectDevice={handleSelectDevice}
                onNavigate={setSection}
              />
            )}
            {section === 'devices' && (
              <DevicesView devices={devices} device={currentDevice} mode={mode} />
            )}
            {section === 'health' && <HealthView device={currentDevice} mode={mode} />}
            {section === 'verify' && (
              <VerifyView
                key={currentDevice.id}
                device={currentDevice}
                job={job}
                onUpdateJob={setJob}
              />
            )}
            {section === 'benchmark' && <BenchmarkView device={currentDevice} />}
            {section === 'retention' && <RetentionView device={currentDevice} />}
            {section === 'history' && <HistoryView device={currentDevice} />}
            {section === 'reports' && <ReportsView device={currentDevice} />}
            {section === 'settings' && (
              <SettingsView
                theme={theme}
                onChangeTheme={setTheme}
                mode={mode}
                onChangeMode={setMode}
              />
            )}
          </Suspense>
        </main>
      </div>
      <HelpModal section={section} open={helpOpen} onClose={() => setHelpOpen(false)} />
    </div>
  );
};

export default App;
