# Troubleshooting

## `npm run dev` port `1420` already in use
Stop any existing Vite dev server process or check which process holds port `1420` before re-running `npm run dev` in `apps/desktop`.

## Benchmark charts show a fallback alert
If WebGL/Canvas is disabled in the browser environment, `EChartBox` displays a fallback notice. Click **Accessible Table** in the Benchmark Studio header to inspect all throughput and latency values in tabular form.

## Device selector appears locked during Verify
Switching targets is intentionally blocked while a simulated verification job is in `running` or `draining` phase. Click **Cancel Safely** to drain and finish the active job first.

## Consent expired before starting Verify
Explicit S2 consent expires after 60 seconds (or when changing scope or target device). Re-check the confirmation box before clicking **Start Simulated Verify**.
