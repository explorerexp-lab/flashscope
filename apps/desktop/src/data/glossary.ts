export interface GlossaryEntry {
  term: string;
  summary: string;
}

export const STORAGE_GLOSSARY: GlossaryEntry[] = [
  {
    term: 'SMART',
    summary:
      'Self-Monitoring, Analysis and Reporting Technology. Reports drive-exposed health counters, but missing or vendor-specific attributes never prove a drive is healthy.',
  },
  {
    term: 'NAND wear',
    summary:
      'Cumulative program/erase cycling of flash memory cells. Only valid when explicitly reported by the controller; never extrapolated into a remaining-life percentage.',
  },
  {
    term: 'TBW',
    summary:
      'Terabytes Written: a manufacturer endurance rating for total host bytes written, not a guarantee against sudden controller or firmware failure.',
  },
  {
    term: 'IOPS',
    summary:
      'Input/Output Operations Per Second, typically measured at small block sizes (such as 4 KiB) and specific queue depths.',
  },
  {
    term: 'Latency',
    summary:
      'Time required to complete an I/O request. Reported as average alongside P50, P95, and P99 percentiles without averaging percentiles together.',
  },
  {
    term: 'Queue depth',
    summary:
      'Number of concurrent in-flight I/O operations issued to the storage device. Higher queue depths can mask single-request latency.',
  },
  {
    term: 'SLC cache',
    summary:
      'Fast single-level-cell write buffer used by TLC/QLC SSDs; sustained writes beyond cache capacity often drop sharply.',
  },
  {
    term: 'Data retention',
    summary:
      'Ability of unpowered or idle media to retain written bits without corruption. Verification proves integrity only over the observed interval.',
  },
  {
    term: 'Capacity fraud',
    summary:
      'Counterfeit firmware reporting more logical capacity than physical flash holds, causing silent wrap-around overwrites or read-back mismatches.',
  },
  {
    term: 'Write amplification',
    summary:
      'Ratio of physical flash writes to logical host writes due to garbage collection and wear levelling.',
  },
  {
    term: 'Reallocated sectors',
    summary:
      'Logical sectors remapped by the controller to spare blocks after encountering uncorrectable errors.',
  },
  {
    term: 'Pending sectors',
    summary:
      'Unstable sectors waiting to be reallocated or successfully rewritten; an active reliability warning sign.',
  },
  {
    term: 'USB protocol limitations',
    summary:
      'Many USB-to-SATA/NVMe bridges block or strip ATA/NVMe SMART passthrough, leaving health telemetry unavailable without implying a fault.',
  },
];
