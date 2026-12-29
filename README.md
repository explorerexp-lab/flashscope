# FlashScope

**Can I trust this drive with the job I have in mind?**

FlashScope is a planned offline storage diagnostic tool for Windows, macOS and Linux. It starts with a common problem. An old USB stick mounts successfully, has no wear counters and claims 64 GB. What can we actually prove before using it again?

A report should tell you how much data survived verification, what failed, what remains unknown and which next step makes sense. A capacity test cannot certify a brand or predict remaining life.

**Development build 0.1.0-dev.** The CLI validates eight embedded reports and recomputes their verdicts. Every demo is a simulation. It does not enumerate or access drives.

With stable Rust installed, run from the repository root.

```sh
cargo run --locked -p flashscope-cli -- --version
cargo run --locked -p flashscope-cli -- --help
cargo run --locked -p flashscope-cli -- demo verified
cargo run --locked -p flashscope-cli -- demo partial
cargo run --locked -p flashscope-cli -- demo corruption --json
```

Use an exact case name. Add `--json` after the name for one machine-readable summary. The partial and corruption examples intentionally return nonzero status even when the program works correctly.

| Case | Exit | Meaning |
|---|---|---|
| `unknown`, `verified` | 0 | Inspection completed with unknown health, or the tested payload matched |
| `blocked` | 3 | Policy refused the test |
| `partial`, `missing` | 4 | Incomplete verification |
| `alias`, `corruption`, `read-error` | 5 | Unsafe or needs attention |

Unsupported commands print usage to stderr and exit with status 2. See [contribution checks](CONTRIBUTING.md) for the full test suite.

## Start here

1. Read [agent instructions](AGENTS.md) and the [safety policy](docs/safety.md).
2. Run `python3 scripts/check.py` from the repository root with Python 3.9+ (Windows users can use `py -3 scripts/check.py`).
3. Open [implementation tickets](docs/backlog.md). The first milestone runs entirely on fixtures.
4. Compare the [sample inspection](fixtures/unknown.json) with the [verification failure](fixtures/corruption.json). These are invented examples.

## Engineering handbook

| For | Read |
|---|---|
| Product and scope | [Requirements](docs/product.md) · [Roadmap and decisions](docs/decisions.md) |
| System design | [Architecture and platforms](docs/architecture.md) · [Engines and upstream sources](docs/engines.md) |
| Implementation | [Contracts and storage](docs/contracts.md) · [CLI and desktop](docs/experience.md) |
| Measurement | [Test methods and verdicts](docs/methods.md) · [Validation and release gates](docs/testing.md) |
| Collaboration | [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [Task queue](docs/backlog.md) |

## Project status

FlashScope is a working name. Open-source distribution is intended. The project license is pending a maintainer decision. No upstream binaries, source trees or device databases are included. Resolve licensing before accepting outside contributions or distributing builds. See [decisions](docs/decisions.md).

If a drive contains irreplaceable data and is showing errors, prioritise recovery. Avoid writing to it or repeatedly scanning it.
