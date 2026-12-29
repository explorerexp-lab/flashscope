# FlashScope Desktop Architecture (`FS-017`)

- **Frontend:** Vite + React 18 + TypeScript + Tailwind CSS + Lucide icons + Apache ECharts under `apps/desktop/src/`.
- **Desktop bridge:** Isolated Tauri 2 crate under [src-tauri/Cargo.toml](../../apps/desktop/src-tauri/Cargo.toml) (`[workspace]` isolated so root CI stays stable; `unsafe_code = "forbid"`).
- **Safety boundaries:** Simulation-only; always displays `SIMULATION MODE · SYNTHETIC DATA ONLY`; no shell, raw-device, or broad filesystem permissions in `capabilities/default.json`.
- **Running standalone in Vite:**
  ```sh
  cd apps/desktop
  npm install
  npm run dev
  ```
