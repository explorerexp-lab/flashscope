# Retention Verification (`FS-014`)

This document describes the retention manifest and verification crate under [crates/retention](../crates/retention/Cargo.toml).

- **Manifests (`manifest.rs`):** Versioned (`CURRENT_MANIFEST_VERSION = 1`), deterministic chunk ordering, canonical manifest digest verification, and strict rejection of absolute paths, `..` traversal, path separators, invalid chunk counts/orders, integer overflow, unsupported versions, and malformed digests.
- **Cryptography boundary:** Uses the `ChunkHasher` trait targeting the reviewed `blake3` crate (`64`-char hex digests) without implementing custom cryptography.
- **Verification (`verifier.rs`):** Verifies in-memory buffers or private temporary directories (rejecting symlinks), distinguishes `VerifiedInterval`, `CorruptedPayload`, `MissingPayload`, `TruncatedPayload`, `UnexpectedPayload`, and `InsufficientBaseline`, and separates verified elapsed time from user-reported unpowered storage time.
