# Frequently Asked Questions

**Does FlashScope touch my real drives right now?**
No. The current build runs exclusively against synthetic in-memory devices and validated JSON fixtures.

**Why does a healthy internal NVMe SSD say `Unknown` or `Refused by Policy` for Verify?**
S2 free-space verification writes test payloads and is refused on system/boot disks, shared APFS containers, multi-extent volumes, encrypted mappings, and read-only media. Read-only inspection leaves capacity verification `unknown`.

**Why doesn't FlashScope show a 0–100% health score?**
Combining missing or vendor-specific SMART counters into a single percentage hides uncertainty and can mislead users into trusting failing or unmonitored drives.

**What does `Passed Scope` prove?**
It proves only that the tested logical byte range (`planned_bytes`) read back without mismatch or alias signatures during that run. It cannot prove untested space or predict future lifespan.
