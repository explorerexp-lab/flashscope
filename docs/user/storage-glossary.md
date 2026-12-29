# Storage Glossary

- **SMART:** Self-Monitoring, Analysis and Reporting Technology. Drive-reported counters; missing or vendor-specific fields never prove health.
- **NAND wear:** Cumulative flash program/erase cycling when explicitly reported by the controller; remaining-life percentages are never fabricated.
- **TBW:** Terabytes Written endurance rating; not a warranty against sudden controller failure.
- **IOPS:** Input/Output Operations Per Second at a given block size and queue depth.
- **Latency:** I/O completion time (Avg, P50, P95, P99); percentiles are never averaged together.
- **Queue depth:** Concurrent in-flight I/O operations.
- **SLC cache:** Fast write buffer on TLC/QLC SSDs; sustained writes past the buffer often drop sharply.
- **Data retention:** Ability of unpowered media to retain written bits; verification proves integrity only over the observed interval.
- **Capacity fraud:** Firmware reporting more capacity than flash holds, causing silent wrap-around overwrites.
- **Write amplification:** Ratio of physical flash writes to logical host writes.
- **Reallocated sectors:** Sectors remapped to spare blocks after uncorrectable errors.
- **Pending sectors:** Unstable sectors awaiting reallocation or rewrite.
- **USB protocol limitations:** USB bridges frequently strip ATA/NVMe SMART passthrough.
