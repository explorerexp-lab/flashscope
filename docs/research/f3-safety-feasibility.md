# F3 Safety Feasibility Study (`FS-011`)

Upstream reference: https://github.com/AltraMayor/f3

## Findings

| Safety Requirement | Can `f3write` / `f3read` Subprocess Enforce It? | Limitation & Classification |
|---|---|---|
| **Strict write budget** | Partial (`--end-at` file ordinal) | Coarsely quantized to **1 GiB** (`1.h2w`, `2.h2w`, ...) increments; cannot cap at arbitrary byte counts. |
| **Reserved free space** | Partial (pre-flight `--end-at` calculation) | Without `--end-at`, `f3write` writes until `ENOSPC`. Pre-flight reserve (`max(256 MiB, 5%)`) can still be eroded by concurrent OS activity (e.g., APFS snapshots). |
| **Target-volume binding** | **No** | `f3write` accepts a directory path string, not an open directory file descriptor (`openat` / `HANDLE`), leaving a TOCTOU window if the volume unmounts or is swapped mid-run. |
| **Exclusive temporary directory** | Partial (caller must create a unique private subdirectory and pass it as the target path) | `f3write` itself writes `N.h2w` directly into the given directory. |
| **Safe interruption & cleanup** | Partial (`SIGINT` stops writes, but no atomic manifest) | Caller must track expected file ordinals externally; `f3write` does not clean up partial files on interruption. |
| **Device removal / file replacement** | **No** | If a mount disappears mid-write on POSIX, path-based writes can spill into the host mountpoint directory unless the kernel fails the open FD. |
| **Windows parity** | **No** | Upstream F3 has no reviewed, redistributable Windows build with equivalent `fsync` and cache-drop guarantees. |

## Conclusion

Until an in-process Rust writer/verifier (or an OS-FD-pinned runner) replaces subprocess path-based invocation, `f3write` S2 execution remains **unsupported / disabled** in production builds (`assess_f3_plan_feasibility` returns `operation_supported: false`), while `adapters/f3` provides deterministic offline parsing and feasibility reporting for `FS-011`.
