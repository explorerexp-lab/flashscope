# Safety policy

The safest successful outcome can be a refusal to run. Record a reason and offer inspection when safe.

| Class | Example | Policy |
|---|---|---|
| S0 | OS metadata | No media content reads requested by FlashScope |
| S1 | SMART query, scan, manifest verification | Documented, supported reads only. Intensive work needs an explicit start |
| S2 | File benchmark or free-space test | Dedicated expendable media, reviewed adapter and fresh confirmation |
| S3 | Filesystem modification | Future design only |
| S4 | Raw writes or imaging to a drive | Future design only |
| S5 | Erasure or sanitisation | Future design only |

OS mounting or background services may independently write. Never describe the application as a forensic write blocker.

## Mandatory S2 sequence

1. Resolve the volume through every mapping to physical media. Require a single recognised external disposable target, one supported data volume, no shared allocation pool, no current user data and no unknown relationships. Deny boot, system, recovery, swap, active application, log and database backing devices and their siblings. External boot disks remain protected.
2. Check capabilities, free space, filesystem limits, permissions, existing I/O errors and concurrent jobs. Require the operator to confirm backups and that the entire device is expendable. A free-space test can destroy data on dishonest media.
3. Show a frozen plan containing device description, size, connection, volume, operation, maximum bytes, expected files, headroom, cleanup and risks. No preselected target or remembered approval. Provide a cancel action first.
4. Bind consent to the exact plan, session, connection generation and target. Require monotonic elapsed time since approval to be strictly less than 60 seconds immediately before start. Consent expires at 60 seconds, on topology change, on restart or after first use. See [ADR 010](adr-010-consent.md). Acquire an exclusive application job lease for the physical parent. This does not exclude other applications.
5. Resolve again from trusted OS handles. Verify the mount and backing identity immediately before opening output. Create an exclusive private test directory on the intended volume. Refuse symlinks, reparse redirects, mount crossings, existing destinations and unsafe path resolution. No fallback to a host directory if unmounted.
6. Require a demonstrated bound on writes and a trustworthy target binding throughout the operation. A child that reopens arbitrary paths after removal may violate this even if the parent checked first. If the platform/engine cannot enforce the boundary, disable that combination. A progress watcher alone is insufficient.
7. Stop issuing new work on cancellation, low space, unexpected loss, changed mapping, timeout or integrity failure. Collect acknowledged bytes and pending I/O state. Keep the lease until termination is confirmed. If an OS call remains stuck, mark the job draining and prevent a new job. Never promise instant cancellation.
8. Clean up only recorded, unchanged owned files on the same verified target. Leave ambiguous leftovers untouched and explain them. Retention payloads stay by explicit choice. Recovery after restart never resumes writes automatically.

## Threats and controls

| Hazard | Required control | Negative case |
|---|---|---|
| Reused device path | Generation and open-handle identity | Same mount, new stick |
| Malformed label | Escaped rendering, bounded strings, no shell | Control characters in model |
| Tool substitution | Approved absolute path, pinned digest, restricted environment | Replaced executable |
| Loss of power | Commit intent before action, reconcile after restart | Missing completion record |
| Data disclosure | Allowlisted export fields and local storage | Serial embedded in stderr |
| False success | Expected totals, complete parser, terminal signal | Truncated JSON after a good sample |
| Untrusted request | Typed plan, OS peer validation, no arbitrary argv | GUI supplies a custom executable |

## Privilege boundary

Begin unprivileged. Unsupported operations remain disabled. A later reviewed helper must authenticate its caller using OS facilities, independently resolve the target and policy, accept only enumerated operations with bounded parameters, reject stale requests and drop privileges promptly. Never run the GUI elevated or expose a network listener. Undocumented controller commands stay outside consumer builds.
