# Security and data-loss reports

Treat wrong-target access, unexpected writes, misleading passes, arbitrary process execution, identifier exposure and privileged helper defects as security or safety incidents.

Use the repository's private vulnerability reporting option if enabled. If unavailable, request a private channel from the maintainer without publishing sensitive details. A verified reporting channel is required before public beta.

Include the build, OS, operation class, expected and actual result, reproduction with synthetic data if possible, and whether any data changed. Omit serials, user names, paths, unredacted logs, disk images and personal files. Never reproduce a destructive incident on the affected drive.

Maintainers should stop distribution of affected builds, disable the affected operation, preserve redacted evidence, reproduce with fixtures, add regression tests and document affected versions and recovery guidance before resuming distribution. See [safety](docs/safety.md).
