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

## Desktop QA baseline

The Vite browser demo and the macOS debug bridge share the synthetic descriptors in apps/desktop/src/data/descriptors.json. The browser enriches them with presentation details. The fixture inspector is independent of the selected device's simulated job. Completion uses the default scenario for that device and never extends verified bytes to a larger requested scope. Consent expires at 60 seconds and is invalidated when the scope or device changes.

From apps/desktop run `npm ci`, `npm run lint`, `npm test` and `npm run build`. The isolated bridge has its own lockfile. From src-tauri run `cargo test --locked` and `cargo build --locked`. For a development launch start the Vite server with `npm run dev` before running `cargo run --locked` in src-tauri.

The UI still simulates job transitions in TypeScript. Native commands are not a complete supervisor integration. No hardware access, persistent history or native release packaging is implied by these tests.
