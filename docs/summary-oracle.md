# Offline verdict regression cases

Run from the repository root with Python 3.9 or newer.

```sh
python3 scripts/summary_oracle.py
python3 scripts/summary_oracle.py --jsonl
```

The first command checks a fixed expectations table against the existing Python fixture validator. The second emits one JSON object per line for independent replay. Each record has a stable case ID, a candidate summary and an expected boolean named `accept`. A report identifying corruption can be valid. Acceptance means the supplied verdict agrees with valid evidence under the [contract](contracts.md).

For future Rust differential tests, stream the generated lines through the fixture decoder, compare validation success with `accept`, and include the case ID on failure. Never import these negative examples into the demo fixture directory. The generator needs no Rust build, devices, third-party packages or network.

Rows test every claimed verdict against five terminal states. Extra cases cover byte encoding and boundaries. This suite cannot test duplicate JSON keys, parser truncation or device policy. Those require separate raw-input and safety tests. The scope is synthetic fixture summaries only.

## Rust replay

Run `cargo test --locked -p flashscope-fixtures` to replay all 670 vectors and check the eight embedded cases. The integration test launches Python 3 as `python` on Windows or `python3` elsewhere. Runtime decoding has no Python dependency. Separate raw input tests cover duplicate keys, truncation and positional arrays. See [ADR 009](adr-009-fixture-decoder.md).
