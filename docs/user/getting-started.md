# Getting Started with FlashScope

> [!IMPORTANT]
> FlashScope is currently in **Milestone 1 (Offline Simulation Mode)**. It does **not** enumerate physical drives, execute external storage tools, or write to real storage media.

## Running the Desktop Frontend (Browser Simulation)

```bash
cd apps/desktop
npm install
npm run dev
```

Open `http://localhost:1420/` in your browser. Every view displays an explicit **SIMULATION MODE · SYNTHETIC DATA ONLY** indicator.

## Running the CLI

From the repository root (requires a Rust toolchain):

```bash
cargo run -p flashscope-cli -- --help
```

The demonstration CLI evaluates synthetic fixtures and prints validated v1 summaries.
