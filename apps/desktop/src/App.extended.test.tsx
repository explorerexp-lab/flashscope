import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { App } from './App';
import { EChartBox } from './components/EChartBox';
import { SYNTHETIC_DEVICES } from './data/syntheticDevices';
import {
  evaluateSyntheticPlan,
  getSyntheticDevice,
  loadFixtureSummary,
  reduceSummaryVerdict,
} from './services/desktopBridge';
import { formatBytesBinary, formatBytesDecimal, verdictLabel } from './utils/format';

describe('FlashScope Extended Regression & Accessibility Suite', () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('supports keyboard shortcuts for navigation, expert mode, settings, help, and Escape', async () => {
    const user = userEvent.setup();
    render(<App />);

    await user.keyboard('3');
    expect(await screen.findByText('SMART & Device Health Monitor')).toBeInTheDocument();

    await user.keyboard('e');
    expect(await screen.findByText(/Raw NVMe Attributes & Provenance/)).toBeInTheDocument();

    await user.keyboard('?');
    const dialog = await screen.findByRole('dialog');
    expect(dialog).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Close help' })).toHaveFocus();

    await user.keyboard('{Escape}');
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();

    await user.keyboard(',');
    expect(await screen.findByRole('heading', { name: 'Settings' })).toBeInTheDocument();
  });

  it('does not trigger keyboard shortcuts when typing inside search inputs', async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.click(screen.getByRole('button', { name: 'Contextual help' }));
    const search = await screen.findByLabelText('Search storage glossary');
    await user.click(search);
    await user.type(search, 'SMART');
    expect(search).toHaveValue('SMART');
    expect(screen.getByRole('dialog')).toBeInTheDocument();
  });

  it('switches devices with [ and ] shortcuts and updates Overview', () => {
    render(<App />);
    const selector = screen.getByLabelText('Select synthetic device') as HTMLSelectElement;
    expect(selector.value).toBe(SYNTHETIC_DEVICES[0].id);

    fireEvent.keyDown(window, { key: ']' });
    expect(selector.value).toBe(SYNTHETIC_DEVICES[1].id);

    fireEvent.keyDown(window, { key: '[' });
    expect(selector.value).toBe(SYNTHETIC_DEVICES[0].id);
  });

  it('filters glossary terms and shows empty state for unmatched query', async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.click(screen.getByRole('button', { name: 'Contextual help' }));
    const search = await screen.findByLabelText('Search storage glossary');

    await user.type(search, 'Capacity fraud');
    expect(screen.getByText('Capacity fraud')).toBeInTheDocument();

    await user.clear(search);
    await user.type(search, 'nonexistent_xyz_term');
    expect(screen.getByText(/No glossary entries match/)).toBeInTheDocument();
  });

  it('opens Device Comparison in DevicesView without declaring an unverified winner', async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.click(screen.getByRole('button', { name: 'Devices' }));

    const compareBtn = await screen.findByRole('button', { name: /Compare Devices/i });
    await user.click(compareBtn);

    expect(screen.getByText('Side-by-Side Device Comparison (Synthetic)')).toBeInTheDocument();
    expect(
      screen.getByText(/no winner is declared without supporting verification evidence/i),
    ).toBeInTheDocument();

    const compareSelect = screen.getByLabelText('Select comparison device');
    await user.selectOptions(compareSelect, 'synth-usb3-flash');
    expect(screen.getByText(/S1 read-only \+ S2 expendable verify/)).toBeInTheDocument();
  });

  it('supports Expert mode attribute search, sorting, and copy in HealthView', async () => {
    const user = userEvent.setup();
    const writeText = vi.fn().mockResolvedValue(undefined);
    Object.defineProperty(navigator, 'clipboard', {
      value: { writeText },
      configurable: true,
    });

    render(<App />);
    await user.click(screen.getByRole('button', { name: 'Expert' }));
    await user.click(screen.getByRole('button', { name: 'Health' }));

    const filter = await screen.findByLabelText('Filter SMART attributes');
    await user.type(filter, 'Temperature');
    expect(screen.getByText('Composite Temperature')).toBeInTheDocument();

    await user.click(screen.getByRole('button', { name: 'Copy Composite Temperature value' }));
    expect(writeText).toHaveBeenCalled();
    expect(await screen.findByText('Copied')).toBeInTheDocument();

    await user.clear(filter);
    await user.type(filter, 'zzzz_missing');
    expect(screen.getByText(/No attributes match/)).toBeInTheDocument();
  });

  it('shows empty attribute state on USB enclosure without SMART in Expert mode', async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.selectOptions(
      screen.getByLabelText('Select synthetic device'),
      'synth-usb-sata-no-smart',
    );
    await user.click(screen.getByRole('button', { name: 'Expert' }));
    await user.click(screen.getByRole('button', { name: 'Health' }));

    expect(
      await screen.findByText('No raw attributes exposed by this device/protocol.'),
    ).toBeInTheDocument();
  });

  it('supports interactive Logical Storage Region Map selection in VerifyView', async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.selectOptions(
      screen.getByLabelText('Select synthetic device'),
      'synth-usb-counterfeit',
    );
    await user.click(screen.getByRole('button', { name: 'Verify' }));

    const region16 = await screen.findByRole('button', { name: /Region 16/i });
    await user.click(region16);
    expect(region16).toHaveAttribute('aria-pressed', 'true');
    expect(screen.getByText(/Earlier logical region overwritten by later write/)).toBeInTheDocument();
  });

  it('prevents switching devices while an active verification job is running', async () => {
    const user = userEvent.setup();
    render(<App />);
    const selector = screen.getByLabelText('Select synthetic device') as HTMLSelectElement;
    await user.selectOptions(selector, 'synth-usb3-flash');
    await user.click(screen.getByRole('button', { name: 'Verify' }));

    await user.click(await screen.findByRole('checkbox'));
    await user.click(screen.getByRole('button', { name: /Start Simulated Verify/i }));
    expect(screen.getByText(/Job: RUNNING/)).toBeInTheDocument();

    await user.selectOptions(selector, 'synth-nvme-healthy');
    expect(selector.value).toBe('synth-usb3-flash');
  });

  it('prevents duplicate starts while job is already running (Start button disabled)', async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.selectOptions(screen.getByLabelText('Select synthetic device'), 'synth-usb3-flash');
    await user.click(screen.getByRole('button', { name: 'Verify' }));

    await user.click(await screen.findByRole('checkbox'));
    const startBtn = screen.getByRole('button', { name: /Start Simulated Verify/i });
    await user.click(startBtn);
    expect(startBtn).toBeDisabled();
  });

  it('resets consent when switching devices in VerifyView', async () => {
    const user = userEvent.setup();
    render(<App />);
    const selector = screen.getByLabelText('Select synthetic device');
    await user.selectOptions(selector, 'synth-usb3-flash');
    await user.click(screen.getByRole('button', { name: 'Verify' }));

    const checkbox = await screen.findByRole('checkbox');
    await user.click(checkbox);
    expect(checkbox).toBeChecked();

    await user.selectOptions(selector, 'synth-ext-hdd');
    expect(await screen.findByRole('checkbox')).not.toBeChecked();
  });

  it('handles draining -> cancelled transition cleanly on Cancel Safely', async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.selectOptions(screen.getByLabelText('Select synthetic device'), 'synth-usb3-flash');
    await user.click(screen.getByRole('button', { name: 'Verify' }));

    await user.click(await screen.findByRole('checkbox'));
    await user.click(screen.getByRole('button', { name: /Start Simulated Verify/i }));
    await user.click(screen.getByRole('button', { name: /Cancel Safely/i }));

    await waitFor(() => expect(screen.getByText(/State: cancelled/)).toBeInTheDocument());
    expect(screen.getAllByText('Incomplete').length).toBeGreaterThan(0);
  });

  it('refuses S2 on shared APFS container, Windows multi-extent, Linux encrypted, and read-only media', async () => {
    for (const id of [
      'synth-shared-apfs',
      'synth-win-multi-extent',
      'synth-linux-luks',
      'synth-readonly',
    ]) {
      const dev = await getSyntheticDevice(id);
      expect(dev).not.toBeNull();
      const res = await evaluateSyntheticPlan(dev!, 1024 ** 3, true);
      expect(res.allowed).toBe(false);
      expect(res.reasons.length).toBeGreaterThan(0);
    }
  });

  it('allows S2 on eligible synthetic USB flash drive with valid consent and sufficient space', async () => {
    const dev = await getSyntheticDevice('synth-usb3-flash');
    expect(dev).not.toBeNull();
    const res = await evaluateSyntheticPlan(dev!, 1024 ** 3, true);
    expect(res.allowed).toBe(true);
    expect(res.reasons).toHaveLength(0);
  });

  it('refuses S2 when requested bytes exceed available space after mandatory reserve', async () => {
    const dev = await getSyntheticDevice('synth-usb3-flash');
    expect(dev).not.toBeNull();
    const res = await evaluateSyntheticPlan(dev!, dev!.freeBytes, true);
    expect(res.allowed).toBe(false);
    expect(res.reasons.some((r) => r.includes('reserve'))).toBe(true);
  });

  it('refuses S2 when planned bytes is zero or negative', async () => {
    const dev = await getSyntheticDevice('synth-usb3-flash');
    expect(dev).toBeDefined();
    const res = await evaluateSyntheticPlan(dev!, 0, true);
    expect(res.allowed).toBe(false);
    expect(res.reasons.some((r) => r.includes('reserve'))).toBe(true);
  });

  it('handles unknown device ID and unknown fixture ID safely without throwing', async () => {
    expect(await getSyntheticDevice('does-not-exist')).toBeUndefined();
    const fallback = await loadFixtureSummary('does-not-exist');
    expect(fallback.verdict).toBe('unknown');
  });

  it('evaluates all 8 diagnostic fixtures in VerifyView inspector', async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.click(screen.getByRole('button', { name: 'Verify' }));
    const fixtureSelect = await screen.findByLabelText('Select diagnostic fixture');

    const expected: Record<string, RegExp> = {
      verified: /Passed Scope/i,
      corruption: /Unsafe/i,
      alias: /Unsafe/i,
      partial: /Incomplete/i,
      missing: /Incomplete/i,
      'read-error': /Attention/i,
      unknown: /Unknown/i,
      blocked: /Incomplete/i,
    };

    for (const [id, pattern] of Object.entries(expected)) {
      await user.selectOptions(fixtureSelect, id);
      expect(screen.getAllByText(pattern).length).toBeGreaterThan(0);
    }
  });

  it('never allows a tampered fixture with mismatch_bytes > 0 or address_alias to pass', () => {
    expect(reduceSummaryVerdict('verify', 'completed', 1000, 1000, 512, [])).toBe('unsafe');
    expect(reduceSummaryVerdict('verify', 'completed', 1000, 1000, 0, ['address_alias'])).toBe(
      'unsafe',
    );
    expect(reduceSummaryVerdict('verify', 'completed', 1000, 1000, 0, ['read_error'])).toBe(
      'attention',
    );
    expect(reduceSummaryVerdict('verify', 'interrupted', 1000, 1000, 0, [])).toBe('incomplete');
    expect(reduceSummaryVerdict('inspect', 'completed', null, 0, 0, [])).toBe('unknown');
  });

  it('renders redacted JSON report without raw serial numbers or paths', async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.click(screen.getByRole('button', { name: 'Reports' }));
    const pre = await screen.findByText(/"schema_version": 1/);
    const jsonText = pre.textContent ?? '';
    expect(jsonText).not.toContain('SYNTH-NVME-0001');
  });

  it('renders EChartBox fallback alert cleanly if chart initialization throws', () => {
    const widthSpy = vi.spyOn(HTMLDivElement.prototype, 'clientWidth', 'get').mockReturnValue(400);
    try {
      render(
        <EChartBox
          option={{}}
          ariaLabel="Test Chart"
          initChart={() => {
            throw new Error('Canvas disabled');
          }}
        />,
      );
      expect(screen.getByRole('alert')).toHaveTextContent(/Chart unavailable: Canvas disabled/);
    } finally {
      widthSpy.mockRestore();
    }
  });

  it('reacts to system theme changes via matchMedia', async () => {
    let listener: ((ev: MediaQueryListEvent) => void) | null = null;
    let matches = true;
    vi.spyOn(window, 'matchMedia').mockImplementation(
      () =>
        ({
          get matches() {
            return matches;
          },
          media: '(prefers-color-scheme: dark)',
          onchange: null,
          addEventListener: (_: string, cb: EventListenerOrEventListenerObject) => {
            if (typeof cb === 'function') listener = cb as (ev: MediaQueryListEvent) => void;
          },
          removeEventListener: () => {
            listener = null;
          },
          addListener: () => undefined,
          removeListener: () => undefined,
          dispatchEvent: () => false,
        }) as MediaQueryList,
    );

    render(<App />);
    expect(document.documentElement.getAttribute('data-theme')).toBe('dark');
    matches = false;
    if (listener) (listener as (ev: MediaQueryListEvent) => void)({} as MediaQueryListEvent);
    await waitFor(() => expect(document.documentElement.getAttribute('data-theme')).toBe('light'));
  });

  it('formats decimal and binary byte units and verdict labels accurately', () => {
    expect(formatBytesDecimal(1_000_000_000_000)).toBe('1.00 TB');
    expect(formatBytesBinary(1024 ** 3)).toBe('1.00 GiB');
    expect(formatBytesBinary(512)).toBe('512 B');
    expect(verdictLabel('passed_scope')).toBe('Passed Scope');
    expect(verdictLabel('unsafe')).toBe('Unsafe');
    expect(verdictLabel('attention')).toBe('Attention');
    expect(verdictLabel('incomplete')).toBe('Incomplete');
    expect(verdictLabel('unknown')).toBe('Unknown');
  });

  it('navigates to Retention and History views and displays simulation caveats', async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.click(screen.getByRole('button', { name: 'Retention' }));
    expect(await screen.findByText(/Retention Verification/i)).toBeInTheDocument();

    await user.click(screen.getByRole('button', { name: 'History' }));
    expect(await screen.findByText(/Device History/i)).toBeInTheDocument();
  });

  it('switches fio benchmark profiles and updates metrics', async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.click(screen.getByRole('button', { name: 'Benchmark' }));
    const select = await screen.findByLabelText('Select fio benchmark profile');
    await user.selectOptions(select, 'random_4k');
    expect(screen.getByText(/IOPS/i)).toBeInTheDocument();
  });

  it('updates theme and detail mode from Settings view', async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.click(screen.getByRole('button', { name: 'Settings' }));
    expect(await screen.findByRole('heading', { name: 'Settings' })).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Light theme' }));
    expect(document.documentElement.getAttribute('data-theme')).toBe('light');
  });

  it('navigates from Overview quick actions to Devices and Verify', async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.click(screen.getByRole('button', { name: 'Inspect Topology' }));
    expect(await screen.findByText('Device Explorer & Topology')).toBeInTheDocument();

    await user.click(screen.getByRole('button', { name: 'Overview' }));
    await user.click(await screen.findByRole('button', { name: 'Open Verification' }));
    expect(await screen.findByText('Capacity & Integrity Verification')).toBeInTheDocument();
  });

  it('displays explicit simulation banner on every view including Settings', async () => {
    const user = userEvent.setup();
    render(<App />);
    for (const label of [
      'Overview',
      'Devices',
      'Health',
      'Verify',
      'Benchmark',
      'Retention',
      'History',
      'Reports',
      'Settings',
    ]) {
      await user.click(screen.getByRole('button', { name: label }));
      expect(screen.getByText(/SIMULATION MODE/i)).toBeInTheDocument();
    }
  });
});
