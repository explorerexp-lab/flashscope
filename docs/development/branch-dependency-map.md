# Branch Dependency Map

Observed remote branches and commit ancestry (`git branch -r`, `git log`):

```mermaid
flowchart TD
  M["origin/main"] --> FS1["origin/fs-001-workspace"]
  M --> FS2["origin/fs-002-summary"]
  FS2 --> FS3["origin/fs-003-fixtures"]
  FS2 --> FS5P["origin/fs-005-policy"]
  M --> FS5SC["origin/fs-005-safety-cases"]
  M --> RSD["origin/research-storage-discovery"]
  M --> FS6["origin/fs-006-supervisor"]
  FS6 --> FS7["origin/fs-007-linux-discovery"]
  FS7 --> FS7I["origin/fs-007-integration"]
  FS7I --> FS9["origin/fs-009-windows-discovery"]
  FS9 --> IPE["origin/integration-platform-engines (120cfaa)"]
  IPE --> QAE["origin/qa-engines (0a3d8d6)"]
  QAE --> FS17["origin/fs-017-desktop (d793d51)"]
  FS17 --> QAD["origin/qa-desktop (64288b4)"]
  QAD --> FS17P["fs-017-desktop-polish (HEAD)"]
```

## Key Integration Checkpoints

| Branch | Latest Observed SHA | Role | Superseded By |
| :--- | :--- | :--- | :--- |
| `origin/qa-engines` | `0a3d8d6` | Validated platform + engine + history + retention crates | `origin/qa-desktop` |
| `origin/fs-017-desktop` | `d793d51` | Initial desktop frontend & Tauri bridge | `origin/qa-desktop` |
| `origin/qa-desktop` | `64288b4` | Codex-repaired Tauri bridge, descriptors & consent fixes | `fs-017-desktop-polish` |
| `fs-017-desktop-polish` | Current branch | Polished UI, lazy bundle, 42 tests, audit & user docs | — |
