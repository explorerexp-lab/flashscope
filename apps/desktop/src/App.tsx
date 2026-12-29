import React, { useEffect, useState } from 'react';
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
import { BenchmarkView } from './views/BenchmarkView';
import { DevicesView } from './views/DevicesView';
import { HealthView } from './views/HealthView';
import { HistoryView } from './views/HistoryView';
import { OverviewView } from './views/OverviewView';
import { ReportsView } from './views/ReportsView';
import { RetentionView } from './views/RetentionView';
import { SettingsView } from './views/SettingsView';
import { VerifyView } from './views/VerifyView';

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
    const prefersDark =
      typeof window !== 'undefined' &&
      typeof window.matchMedia === 'function' &&
      window.matchMedia('(prefers-color-scheme: dark)').matches;
    const resolved = theme === 'system' ? (prefersDark ? 'dark' : 'light') : theme;
    document.documentElement.setAttribute('data-theme', resolved);
  }, [theme]);

  const currentDevice =
    devices.find((d) => d.id === selectedDeviceId) ?? devices[0];

  const handleSelectDevice = (id: string) => {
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
  };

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
          {section === 'overview' && (
            <OverviewView
              devices={devices}
              device={currentDevice}
              onSelectDevice={handleSelectDevice}
              onNavigate={setSection}
            />
          )}
          {section === 'devices' && <DevicesView device={currentDevice} mode={mode} />}
          {section === 'health' && <HealthView device={currentDevice} mode={mode} />}
          {section === 'verify' && (
            <VerifyView key={currentDevice.id} device={currentDevice} job={job} onUpdateJob={setJob} />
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
        </main>
      </div>
      <HelpModal section={section} open={helpOpen} onClose={() => setHelpOpen(false)} />
    </div>
  );
};

export default App;
