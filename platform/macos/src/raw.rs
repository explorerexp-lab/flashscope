//! Raw synthetic macOS Disk Arbitration, IOKit, and APFS metadata.
//! No live Disk Arbitration, IOKit, `diskutil`, or hardware access occurs in this crate.

/// Error returned when a macOS metadata source fails to supply a snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceError {
    pub message: String,
}

/// Synthetic `DADisk` + `IOKit` `IOMedia` / `IOBlockStorageDevice` record.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RawMacOsDisk {
    pub bsd_name: String,
    pub io_registry_entry_id: u64,
    pub parent_bsd_name: Option<String>,
    pub media_whole: bool,
    pub is_internal: bool,
    pub protocol: String,
    pub removable: bool,
    pub ejectable: bool,
    pub writable: bool,
    pub size_bytes: u64,
    pub serial_number: Option<String>,
    pub media_uuid: Option<String>,
    pub volume_uuid: Option<String>,
    pub volume_name: Option<String>,
    pub volume_kind: Option<String>,
    pub mount_point: Option<String>,
    pub is_efi_partition: bool,
    pub is_disk_image: bool,
    pub smart_status: String,
    pub apple_silicon_host: bool,
}

/// Synthetic APFS physical store mapping (`AppleAPFSMedia`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawApfsPhysicalStore {
    pub store_bsd_name: String,
    pub container_bsd_name: String,
    pub backing_partition_bsd_name: String,
}

/// Synthetic APFS container (`AppleAPFSContainer`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawApfsContainer {
    pub container_bsd_name: String,
    pub container_uuid: String,
    pub physical_store_bsds: Vec<String>,
    pub has_local_snapshots: bool,
}

/// Synthetic APFS volume (`AppleAPFSVolume`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RawApfsVolume {
    pub volume_bsd_name: String,
    pub container_bsd_name: String,
    pub volume_uuid: String,
    pub roles: Vec<String>,
    pub encrypted: bool,
    pub filevault: bool,
    pub mount_point: Option<String>,
    pub writable: bool,
    pub size_bytes: u64,
}

/// Complete synthetic macOS storage metadata snapshot.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RawMacOsSnapshot {
    pub disks: Vec<RawMacOsDisk>,
    pub apfs_stores: Vec<RawApfsPhysicalStore>,
    pub apfs_containers: Vec<RawApfsContainer>,
    pub apfs_volumes: Vec<RawApfsVolume>,
    pub events_lost: bool,
}

/// Dependency-injection port for macOS metadata collection.
pub trait MacOsMetadataSource {
    fn collect_snapshot(&self) -> Result<RawMacOsSnapshot, SourceError>;
}

/// Deterministic in-memory metadata source for offline testing.
#[derive(Clone, Debug)]
pub struct InMemoryMacOsSource {
    snapshot: RawMacOsSnapshot,
}

impl InMemoryMacOsSource {
    pub fn new(snapshot: RawMacOsSnapshot) -> Self {
        Self { snapshot }
    }
}

impl MacOsMetadataSource for InMemoryMacOsSource {
    fn collect_snapshot(&self) -> Result<RawMacOsSnapshot, SourceError> {
        Ok(self.snapshot.clone())
    }
}
