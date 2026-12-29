# ADR 010 · Consent expires at 60 seconds

FS-005 applies the same exclusive deadline to both resolved and unresolved targets. Measure elapsed time from approval with a monotonic clock. A start at 59.999 seconds can satisfy the age check. At 60.000 seconds or later, refuse and request fresh consent. This is a start deadline, not a running job timeout.

Checking whole elapsed seconds with a strict greater-than comparison would admit starts until just before 61 seconds. An exclusive limit can require a new confirmation after a delay, which preserves the intended 60-second window. Later supervisors must compute elapsed duration before truncating to seconds and reject untrustworthy clock data.

Regression cases cover ages 59, 60 and 61 on an otherwise eligible target and the expiry reason at 60 when the target cannot be resolved. The simulator accepts synthetic ages only.
