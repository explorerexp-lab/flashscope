# Understanding Diagnostic Results

FlashScope uses five deterministic verdicts defined in [contracts.md](../contracts.md):

| Verdict | Meaning |
| :--- | :--- |
| `passed_scope` | All planned bytes in the tested scope were verified with zero mismatches or alias findings. **Does not guarantee untested capacity or future lifespan.** |
| `unsafe` | Confirmed byte mismatch or address-alias (counterfeit capacity) signature detected. |
| `attention` | I/O read errors or warning-level telemetry observed; requires caution and backup. |
| `incomplete` | Operation was cancelled, interrupted, refused, or verified fewer bytes than planned. Never promoted to `passed_scope`. |
| `unknown` | Read-only inspection without write verification, or unavailable telemetry. |

## Key Principles

- **Corruption vs. Counterfeiting:** Corruption means stored bytes changed or failed read-back; counterfeiting (`address_alias`) means firmware wraps/aliases logical addresses onto smaller physical flash, overwriting earlier blocks.
- **Unknown Health vs. Failure:** Unavailable SMART telemetry (common over USB bridges) means health cannot be determined — it is never reported as either healthy or failed.
- **SMART Limitations:** SMART counters can warn of failing media, but normal SMART values never guarantee a drive will not fail suddenly.
