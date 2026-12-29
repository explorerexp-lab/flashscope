# Implementation tickets

FS-001 bootstraps the workspace. Start FS-002 once FS-001 merges. Track assignments and completion in GitHub issues or the current PR list. Link merged work before starting dependants. Use one ticket per PR. Ticket dependencies establish order, not authorisation to access hardware.

## M0 · Offline demonstration

### FS-001 · Bootstrap the workspace

**Depends on** nothing. **Owns** root Cargo files, `crates/core`, `apps/cli`, CI and build documentation.

- Create a stable Rust workspace with `flashscope-core` and `flashscope-cli`. Commit Cargo.lock. Start with no third-party runtime dependencies. Record the tested Rust version and edition. Do not add a GUI, async runtime or device code.
- Add `flashscope-cli --version` and a usage message for unsupported commands. Test the version and nonzero unknown-command exit. Avoid empty crates for future work.
- Add least-privilege CI for Ubuntu, macOS and Windows. Pin actions to reviewed commits. Run the [contribution checks](../CONTRIBUTING.md) without secrets or hardware. Document the local commands.
- Done when the documentation checks and local Rust checks pass, unknown arguments do not access devices, and the CI matrix is configured. Report unobserved CI results explicitly.

### FS-002 · Implement summary validation and reduction

**Depends on** FS-001. **Owns** `crates/core` and its tests.

Implement [summary rules](contracts.md) with typed operations, states, codes and checked u64 counts. Separate parsing, validation and reduction. Test exact u64 limits, addition overflow, duplicate codes, alias after interruption, refusal and missing payload. No OS calls. A customer-supplied verdict cannot override evidence.

### FS-003 · Build fixture adapter

**Depends on** FS-002. **Owns** `crates/fixtures`, shared Cargo changes and fixtures.

Add a reviewed JSON decoder with strict unknown-field and duplicate-key rejection. Embed cases at compile time using a fixed allowlist. No environment-based adapter selection. Test every fixture plus invalid versions, malformed decimal values, altered verdicts and observed-source substitution. Ensure invalid case names cannot access filesystem paths.

### FS-004 · Deliver demonstration CLI

**Depends on** FS-003. **Owns** `apps/cli` and CLI tests.

Implement [CLI examples](experience.md). Assert every output and exit status through process tests. Compare parsed JSON to the fixtures. Verify a corrupt case exits 5 and truncated input cannot pass. Document actual commands in README and mark only implemented capabilities.

### FS-005 · Safety policy simulator

**Depends on** FS-002. **Owns** `crates/core/src/policy` and unit tests. Coordinate module registration with the owner of core.

Evaluate synthetic inventory and proposed jobs without side effects. Generate typed reasons for every denial in [safety](safety.md). Include swapped media, multi-extent, shared container, unknown parent, lost event and expired consent. No simulator result can enable a real write.

## Later work

| ID | Depends on | Deliverable and acceptance |
|---|---|---|
| FS-006 | FS-004, FS-005 | Application supervisor with simulated events. Duplicate events are idempotent and a crash cannot yield success |
| FS-007 | FS-006 | Linux graph adapter. Validate synthetic LVM, binds and swap before opt-in S0 lab comparison |
| FS-008 | FS-006 | macOS graph adapter. Test shared APFS and reader card replacement |
| FS-009 | FS-006 | Windows graph adapter. Test folder mounts, multi-extent and reused drive letters |
| FS-010 | FS-006 | Versioned smartctl parser. Combine JSON with status flags, unsupported bridge and stale log cases |
| FS-011 | FS-006 | F3 parser and bounded-plan feasibility. Document a disabled result if safety proof fails |
| FS-012 | FS-006 | fio profile compiler and parser. Verify units, histograms and interval semantics without executing jobs |
| FS-013 | FS-006 | Opt-in history. Test rollback, ambiguous matches, purge and redacted export |
| FS-014 | FS-013 | Retention using generated data in private temporary storage. Test changed and missing chunks |
| FS-015 | FS-007 through FS-012 | Per-platform read-only integration review. Enable only validated S0/S1 combinations |
| FS-016 | FS-015 | Separate S2 design review and disposable-media lab trial. Require target binding and budget evidence per engine |
| FS-017 | FS-004, FS-006 | Fixture-only desktop shell. Mirror CLI semantics and keyboard navigation |
| FS-018 | FS-014, FS-016, FS-017 | Integrate approved capabilities. Publish compatibility matrix and pass release gates |

FS-007, FS-008 and FS-009 can progress independently once shared traits are merged. Designate one workspace manifest editor for simultaneous work. If a ticket requires an unapproved dependency, record the review in the PR before merging.

## Copyable first assignment

> Read AGENTS.md and docs/backlog.md. Implement only FS-001. Inspect existing work first. Use no physical devices, diagnostic engines or elevated privileges. Run all applicable checks, report observed results and list the files changed. Stop before FS-002.
