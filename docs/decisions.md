# Decision record and roadmap

Foundation 0.1.0 is the documentation version. Product releases follow demonstrated capabilities. These are proposed project defaults for initial implementation, subject to maintainer review.

| ADR | Decision | Alternative and consequence | Revisit when |
|---|---|---|---|
| 001 | Rust core and CLI first | UI-first prototypes risk duplicating policy. A CLI gives deterministic tests | Desktop requirements expose a missing port |
| 002 | Integrate reviewed engines via adapters | Forking or linking adds maintenance and licensing work. External tools introduce parser and target-binding risks | Adapter cannot enforce safety or report coverage |
| 003 | Fixture-only first milestone | Direct hardware exploration is faster initially but cannot reproduce rare failures reliably | M0 gates pass |
| 004 | Scoped findings over a health percentage | A universal score hides missing telemetry and incomparable evidence | Validated device-specific evidence becomes available |
| 005 | Local opt-in history and portable redacted reports | Cloud sync adds identifier exposure and availability dependencies | Separate consent and privacy design approved |
| 006 | No raw writes in v1 | Limits coverage but avoids prematurely introducing destructive maintenance | Independent review and lab capacity exist |
| 007 | Tauri 2, React and TypeScript for later desktop | Native per-OS apps increase duplication. Webview privileges need review | Fixture prototype fails accessibility or footprint tests |
| 008 | GPL-3.0-or-later is a candidate only | Permissive licensing may help reuse. No license is granted by this proposal | Maintainer approves exact license and provenance review |

Add new records with date, owner, status, context, alternatives, consequences, verification and superseded record. Never overwrite historical rationale.

## Release sequence

| Milestone | Outcome | Dependency |
|---|---|---|
| M0 | Offline example CLI and simulated denials | FS-001 to FS-005 |
| M1 | Read-only inventory and health preview | Supervisor, native mapping and parser gates |
| M2 | Controlled verification and benchmark preview | Per-engine safety review and lab evidence |
| M3 | History, retention, desktop and recommendations | Cross-interface replay and privacy review |
| 1.0 | Supported diagnostics with explicit compatibility matrix | All stable gates |
| 1.x | Evaluate verified image creation | Separate source and destination model |
| 2.x | Evaluate recovery, cloning, partition workflows and technician tools | New threat model for each operation |
| 3.x | Evaluate sanitisation and optional fleet management | Device-specific evidence and separate privacy review |

## Questions that block later releases

- Can F3 obey a strict byte reserve and remain bound to the correct volume during removal on each OS? Demonstrate this in isolation or disable that path.
- Which Windows build is reproducible and redistributable? Verify exact source and runtime dependencies.
- Which macOS bridges expose documented telemetry without third-party drivers? Test and publish exact combinations.
- What device evidence permits a returning medium to be linked without exposing identifiers? Measure false matches against duplicate devices.
- Who owns signing, security response, license approval and release rollback? These are maintainer decisions before public distribution.
