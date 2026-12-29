# Independent Frontend Source & Visual Audit (`FS-017`)

Reviewed on `origin/qa-desktop` (`64288b4`) and verified after polish on `fs-017-desktop-polish`.

## Findings Identified & Resolved in `fs-017-desktop-polish`

### `AUDIT-FE-001` (P2 — Resolved) — Benchmark `dataZoom` slider overlapped X-axis time labels
- **File:** [BenchmarkView.tsx](../../apps/desktop/src/views/BenchmarkView.tsx)
- **Existing behaviour (before):** `grid.bottom: 42` caused the ECharts `dataZoom` slider to overlap the `1s..10s` X-axis labels (observed in headless Chrome `1440×900` screenshot).
- **Resolution:** Increased `grid.bottom` to `64` and anchored the slider at `bottom: 6`.

### `AUDIT-FE-002` (P2 — Resolved) — Monolithic `echarts` import inflated initial bundle to `1,281.81 kB`
- **File:** [EChartBox.tsx](../../apps/desktop/src/components/EChartBox.tsx), [App.tsx](../../apps/desktop/src/App.tsx)
- **Existing behaviour (before):** `import * as echarts from 'echarts'` pulled the full ECharts distribution into the single `1,281.81 kB` (`413.19 kB` gzip) entry chunk.
- **Resolution:** Switched to modular `echarts/core` (`LineChart`, `BarChart`, `GridComponent`, `TooltipComponent`, `LegendComponent`, `DataZoomComponent`, `CanvasRenderer`) and route-level `React.lazy` splitting. Entry JS dropped to `214.01 kB` (`64.41 kB` gzip), an 83.3% initial payload reduction.

### `AUDIT-FE-003` (P3 — Resolved) — Logical Storage Region Map lacked keyboard interactivity and offset detail
- **File:** [VerifyView.tsx](../../apps/desktop/src/views/VerifyView.tsx)
- **Existing behaviour (before):** Region cells were non-interactive `<div>` elements with `title` attributes only.
- **Resolution:** Converted cells to keyboard-focusable `<button>` elements with `aria-pressed`, `aria-label`, tested/untested counts, and a live detail bar showing logical byte offset and diagnostic explanation.

### `AUDIT-FE-004` (P3 — Resolved) — `system` theme did not subscribe to OS `prefers-color-scheme` changes
- **File:** [App.tsx](../../apps/desktop/src/App.tsx)
- **Resolution:** Added `matchMedia('(prefers-color-scheme: dark)').addEventListener('change', ...)` with unmount cleanup.

## Remaining Frontend Limitations

- **Tauri runtime IPC fallback:** Browser-only development (`npm run dev`) uses in-memory TypeScript simulation adapters in [desktopBridge.ts](../../apps/desktop/src/services/desktopBridge.ts) when `window.__TAURI_INTERNALS__.invoke` is absent; full Tauri IPC round-trips require a Rust-equipped host.
- **Automated `axe-core` scan:** Offline npm proxy (`403 Forbidden`) prevented installing `axe-core`; accessibility checks were verified via Testing Library role/label queries, focus management tests, and headless Chrome DOM checks.
