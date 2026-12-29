import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';
import App from './App';
import { reduceSummaryVerdict } from './services/desktopBridge';
import { formatBytesBinary, formatBytesDecimal } from './utils/format';

describe('FlashScope Desktop Simulation UI', () => {
  it('always displays the simulation mode indicator', () => {
    render(<App />);
    expect(screen.getByRole('status', { name: /Simulation Mode Active/i })).toBeInTheDocument();
  });

  it('navigates across all 9 sidebar sections', async () => {
    const user = userEvent.setup();
    render(<App />);
    for (const label of [
      'Devices',
      'Health',
      'Verify',
      'Benchmark',
      'Retention',
      'History',
      'Reports',
      'Settings',
      'Overview',
    ]) {
      await user.click(screen.getByRole('button', { name: label }));
    }
    expect(screen.getByRole('heading', { name: /Diagnostic Overview/i })).toBeInTheDocument();
  });

  it('switches themes and Standard/Expert mode', async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.click(screen.getByRole('button', { name: 'Dark theme' }));
    expect(document.documentElement.getAttribute('data-theme')).toBe('dark');

    await user.click(screen.getByRole('button', { name: 'Expert' }));
    await user.click(screen.getByRole('button', { name: 'Health' }));
    expect(screen.getByText(/Raw NVMe Attributes/i)).toBeInTheDocument();
  });

  it('selects USB device without SMART and never fabricates wear', async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.selectOptions(
      screen.getByLabelText('Select synthetic device'),
      'synth-usb3-flash',
    );
    await user.click(screen.getByRole('button', { name: 'Health' }));
    expect(screen.getByText(/Telemetry Unavailable/i)).toBeInTheDocument();
    expect(screen.getByText(/Not Reported/i)).toBeInTheDocument();
  });

  it('refuses S2 verification on protected internal system disk', async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.click(screen.getByRole('button', { name: 'Verify' }));
    await user.click(screen.getByRole('checkbox'));
    await user.click(screen.getByRole('button', { name: /Start Simulated Verify/i }));
    expect(screen.getByRole('alert')).toHaveTextContent(/Operation Refused by Policy/i);
  });

  it('supports simulated verification and safe cancellation without passing incomplete runs', async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.selectOptions(
      screen.getByLabelText('Select synthetic device'),
      'synth-usb3-flash',
    );
    await user.click(screen.getByRole('button', { name: 'Verify' }));
    await user.click(screen.getByRole('checkbox'));
    await user.click(screen.getByRole('button', { name: /Start Simulated Verify/i }));
    await user.click(screen.getByRole('button', { name: /Cancel Safely/i }));
    expect(screen.getByText(/State: cancelled/i)).toBeInTheDocument();
    expect(screen.getByText('Incomplete')).toBeInTheDocument();
  });

  it('renders unsafe fixture findings and redacted JSON report', async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.selectOptions(
      screen.getByLabelText('Select synthetic device'),
      'synth-usb-counterfeit',
    );
    await user.click(screen.getByRole('button', { name: 'Reports' }));
    expect(screen.getByText(/"address_alias"/)).toBeInTheDocument();
    expect(screen.getByText(/"verdict": "unsafe"/)).toBeInTheDocument();
  });

  it('toggles accessible benchmark table and preserves MB/s vs MiB/s', async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.click(screen.getByRole('button', { name: 'Benchmark' }));
    expect(screen.getByText(/182\.4 MiB\/s/)).toBeInTheDocument();
    expect(screen.getByText(/MB\/s \(decimal\)/)).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Accessible Table' }));
    expect(screen.getByRole('table')).toBeInTheDocument();
  });

  it('selects topology nodes in Device Explorer and opens contextual help', async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.click(screen.getByRole('button', { name: 'Devices' }));
    await user.click(screen.getByRole('button', { name: /disk0s1 \(EFI\)/i }));
    expect(screen.getByText(/Selected Node: disk0s1 \(EFI\)/i)).toBeInTheDocument();

    await user.click(screen.getByRole('button', { name: 'Contextual help' }));
    expect(screen.getByRole('dialog')).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Close help' }));
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  });

  it('preserves core verdict precedence and byte formatting', () => {
    expect(reduceSummaryVerdict('verify', 'cancelled', 1000, 500, 1, ['data_mismatch'])).toBe(
      'unsafe',
    );
    expect(reduceSummaryVerdict('verify', 'cancelled', 1000, 500, 0, [])).toBe('incomplete');
    expect(formatBytesDecimal(64_000_000_000)).toBe('64.00 GB');
    expect(formatBytesBinary(1_073_741_824)).toBe('1.00 GiB');
  });
});

describe('simulation safeguards', () => {
  async function selectCase(id: string) {
    const user = userEvent.setup();
    render(<App />);
    await user.selectOptions(screen.getByLabelText('Select synthetic device'), id);
    await user.click(screen.getByRole('button', { name: 'Verify' }));
    await user.click(screen.getByRole('checkbox'));
    return user;
  }

  it.each(['synth-usb-counterfeit', 'synth-corrupted'])('preserves unsafe evidence on %s', async id => {
    const user = await selectCase(id);
    await user.click(screen.getByRole('button', {name: /Start Simulated Verify/i}));
    await user.click(screen.getByRole('button', {name: /Simulate Completion/i}));
    expect(screen.getAllByText('Unsafe')).toHaveLength(2);
    expect(screen.getByRole('checkbox')).not.toBeChecked();
  });

  it('invalidates consent on scope change and never extends the fixture pass', async () => {
    const user = await selectCase('synth-usb3-flash');
    await user.selectOptions(screen.getByLabelText('Verification scope in GiB'), '4');
    expect(screen.getByRole('checkbox')).not.toBeChecked();
    await user.click(screen.getByRole('checkbox'));
    await user.click(screen.getByRole('button', {name: /Start Simulated Verify/i}));
    await user.click(screen.getByRole('button', {name: /Simulate Completion/i}));
    expect(screen.getByText('Incomplete')).toBeInTheDocument();
  });
});

it('refuses consent at the exact 60-second deadline', async () => {
  const user = userEvent.setup();
  render(<App />);
  await user.selectOptions(screen.getByLabelText('Select synthetic device'), 'synth-usb3-flash');
  await user.click(screen.getByRole('button', {name: 'Verify'}));
  const clock = vi.spyOn(performance, 'now').mockReturnValue(1);
  try {
    await user.click(screen.getByRole('checkbox'));
    clock.mockReturnValue(60001);
    await user.click(screen.getByRole('button', {name: /Start Simulated Verify/i}));
    expect(screen.getByRole('alert')).toHaveTextContent('Operation Refused');
  } finally {
    clock.mockRestore();
  }
});
