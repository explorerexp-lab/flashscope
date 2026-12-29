# Hotplug Event Normalisation Proposal

## Normalised Event Stream

All three platform trackers (`SessionTracker`, `MacOsSessionTracker`, `WindowsSessionTracker`) map OS-specific notifications into five normalised lifecycle events:

1. **`DeviceAttached`:** Allocates a new opaque `session_id`, increments `global_generation`, and binds the attachment to `(session_id, generation)`.
2. **`DeviceRemoved`:** Increments `global_generation`, invalidates matching `session_id`, sets `rescan_required = true`.
3. **`MediaReplaced`:** (Card reader slot swap where `Connection` stays alive) Invalidates old `session_id`, increments `global_generation`, allocates new `session_id`, sets `rescan_required = true`.
4. **`PathOrIdentifierReused`:** (Reused `/dev/sdX`, `diskN`, or Windows drive letter / changed Volume GUID) Invalidates all prior sessions holding that path/letter, increments `global_generation`, sets `rescan_required = true`.
5. **`EventStreamOverflow`:** (`udev` `ENOBUFS`, dropped `DiskArbitration` callback, or missed `CM_Register_Notification`) Increments `global_generation`, invalidates **all** active sessions, sets `rescan_required = true`.

## Safety Invariant

While `rescan_required == true`, **every** volume/target reports `RescanRequired` and `s2_eligible == false` until a fresh full topology snapshot completes and clears `rescan_required` with a new `generation`.
