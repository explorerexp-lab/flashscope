# Device Identity & Confidence Proposal

## Identity Hierarchy

| Confidence Tier | Evidence | Allowed Use |
|---|---|---|
| **Strong** | Unique non-empty `serial` + `wwn`/`eui64`/`volume_uuid` + OS kernel/registry attachment ID (`io_registry_entry_id` / `pnp_instance_id` / `syspath`+`major:minor`) | Live session binding + conservative history suggestion |
| **Moderate** | OS attachment ID + model + capacity, but missing or bridge-stripped `serial` | Display and S0/S1 inspection only (`AmbiguousIdentity` blocks S2) |
| **Weak / Conflicting** | Duplicate `serial` across attached drives, duplicate `major:minor` / `disk_number` / `bsd_name` / `VolumeGUID` | Fail closed for S2; isolate history; require manual resolution |

## Invariants

- **Never promote mutable paths to identity:** Linux `/dev/sdX`, macOS `/dev/diskN` & `/Volumes/Name`, and Windows drive letters (`E:\`) are display/mount attributes only.
- **Normalize case-insensitively where OS requires:** Windows Volume GUIDs (`\\?\Volume{...}\`), drive letters, and folder mount paths are normalized to canonical case before deduplication.
- **Trim whitespace-only serials:** Empty or whitespace-only serial strings (`"   "`) are treated as missing (`None`).
