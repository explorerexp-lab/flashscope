export type NavSection =
  | 'overview'
  | 'devices'
  | 'health'
  | 'verify'
  | 'benchmark'
  | 'retention'
  | 'history'
  | 'reports'
  | 'settings';

export type ThemePreference = 'system' | 'light' | 'dark';
export type ViewMode = 'standard' | 'expert';

export type SummaryVerdict = 'unsafe' | 'attention' | 'incomplete' | 'unknown' | 'passed_scope';
export type SummaryState = 'completed' | 'cancelled' | 'failed' | 'interrupted' | 'refused';
export type SummaryOperation = 'inspect' | 'verify';
export type FindingCode =
  | 'telemetry_unavailable'
  | 'data_mismatch'
  | 'address_alias'
  | 'read_error'
  | 'missing_payload';

export interface SummaryV1 {
  schema_version: 1;
  source: 'fixture' | 'observed';
  operation: SummaryOperation;
  state: SummaryState;
  reported_bytes: string | null;
  planned_bytes: string | null;
  verified_bytes: string;
  mismatch_bytes: string;
  findings: FindingCode[];
  verdict: SummaryVerdict;
}

export type TopologyNodeKind =
  | 'connection'
  | 'physical_medium'
  | 'partition'
  | 'container_or_mapping'
  | 'volume'
  | 'mount_point';

export interface TopologyNode {
  id: string;
  kind: TopologyNodeKind;
  label: string;
  detail: string;
  parentIds: string[];
  protectedReason?: string;
}

export interface PartitionSegment {
  id: string;
  label: string;
  role: 'data' | 'efi' | 'recovery' | 'swap' | 'system' | 'apfs_container' | 'luks';
  sizeBytes: number;
  filesystem: string;
}

export type SmartProtocol = 'NVMe' | 'ATA' | 'SCSI' | 'USB_NO_TELEMETRY';

export interface SmartAttributeRow {
  id: number | string;
  name: string;
  value: string;
  worst?: string;
  threshold?: string;
  rawValue: string;
  unit: string;
  provenance: string;
}

export interface SmartHealthProfile {
  protocol: SmartProtocol;
  telemetryAvailable: boolean;
  unavailableReason?: string;
  temperatureCelsius: number | null;
  wearUsedPercent: number | null;
  powerOnHours: number | null;
  plainSummary: string;
  warnings: string[];
  nextSteps: string[];
  attributes: SmartAttributeRow[];
  historicalErrors: string[];
  unsupportedFields: string[];
}

export type LogicalRegionStatus =
  | 'untested'
  | 'verified'
  | 'slow'
  | 'corrupted'
  | 'unreadable'
  | 'suspected_alias';

export interface LogicalRegion {
  index: number;
  offsetLabel: string;
  status: LogicalRegionStatus;
}

export interface SyntheticDevice {
  id: string;
  name: string;
  syntheticBadge: string;
  model: string;
  platform: 'macOS' | 'Windows' | 'Linux';
  transport: string;
  negotiatedSpeed: string | null;
  reportedBytes: number;
  freeBytes: number;
  filesystem: string;
  mountPath: string | null;
  hardwareIds: {
    serial: string | null;
    wwn: string | null;
    sessionId: string;
    generation: number;
  };
  s2Eligible: boolean;
  s2BlockReasons: string[];
  strongestVerdict: SummaryVerdict;
  strongestSummaryText: string;
  capabilities: {
    inspectTopology: string;
    smartTelemetry: string;
    verifyWrite: string;
    benchmarkRead: string;
  };
  topologyNodes: TopologyNode[];
  partitions: PartitionSegment[];
  health: SmartHealthProfile;
  defaultFixtureId: string;
  logicalRegions: LogicalRegion[];
}

export interface FioProfileSpec {
  id: string;
  name: string;
  workload: 'Seq Read' | 'Seq Write' | 'Rand Read 4K' | 'Rand Write 4K' | 'Mixed R/W';
  blockSize: string;
  queueDepth: number;
  durationSecs: number;
  cachePolicy: 'Direct I/O' | 'Buffered';
  safetyClass: 'S1' | 'S2';
  testedBytes: number;
  seqReadMiBs: number;
  seqWriteMiBs: number;
  randReadIops: number;
  randWriteIops: number;
  avgLatencyUs: number;
  p50LatencyUs: number;
  p95LatencyUs: number;
  p99LatencyUs: number;
  consistencyPercent: number;
  timeSeriesMiBs: { sec: number; readMiBs: number; writeMiBs: number }[];
}

export interface SimulatedJobState {
  jobId: string;
  deviceId: string;
  phase: 'idle' | 'consent_preview' | 'running' | 'draining' | 'finished';
  plannedBytes: number;
  verifiedBytes: number;
  mismatchBytes: number;
  findings: FindingCode[];
  terminalState: SummaryState | null;
  verdict: SummaryVerdict | null;
  progressPercent: number;
}
