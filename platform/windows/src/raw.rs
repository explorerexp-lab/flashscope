//! Raw synthetic Windows storage metadata and collector dependency-injection port.
//! No live Win32, SetupAPI, WMI, or `DeviceIoControl` calls occur in this crate.

/// Error returned when a Windows metadata source fails to supply a snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceError {
    pub message: String,
}

/// Synthetic `\\.\PhysicalDriveN` and `STORAGE_DEVICE_DESCRIPTOR` metadata.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RawPhysicalDisk {
    pub disk_number: u32,
    pub device_path: String,
    pub pnp_instance_id: String,
    pub bus_type: String,
    pub vendor_id: Option<String>,
    pub product_id: Option<String>,
    pub serial_number: Option<String>,
    pub unique_id: Option<String>,
    pub size_bytes: u64,
    pub is_read_only: bool,
    pub is_removable: bool,
    pub is_virtual_disk: bool,
    pub is_storage_space_virtual: bool,
    pub storage_pool_id: Option<String>,
}

/// Synthetic `DISK_EXTENT` from `IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawDiskExtent {
    pub disk_number: u32,
    pub starting_offset: u64,
    pub extent_length: u64,
}

/// Synthetic partition entry on a physical disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawPartition {
    pub disk_number: u32,
    pub partition_number: u32,
    pub starting_offset: u64,
    pub partition_length: u64,
    pub role: String,
}

/// Synthetic Windows volume (`\\?\Volume{GUID}\`) and mount paths.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RawVolume {
    pub volume_guid: String,
    pub mount_paths: Vec<String>,
    pub has_reparse_point: bool,
    pub filesystem: String,
    pub is_read_only: bool,
    pub bitlocker_protected: bool,
    pub size_bytes: u64,
    pub extents: Vec<RawDiskExtent>,
}

/// Synthetic Storage Spaces pool (`MSFT_StoragePool` -> `MSFT_PhysicalDisk`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawStoragePool {
    pub pool_id: String,
    pub backing_disk_numbers: Vec<u32>,
}

/// Complete synthetic Windows storage metadata snapshot.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RawWindowsSnapshot {
    pub disks: Vec<RawPhysicalDisk>,
    pub partitions: Vec<RawPartition>,
    pub volumes: Vec<RawVolume>,
    pub storage_pools: Vec<RawStoragePool>,
    /// Dynamically observed Windows installation root (e.g. `C:\Windows` or `D:\Windows`).
    pub windows_system_root: String,
    /// Dynamically observed active pagefile paths (e.g. `D:\pagefile.sys`).
    pub pagefile_paths: Vec<String>,
    pub events_lost: bool,
}

/// Dependency-injection port for Windows metadata collection.
pub trait WindowsMetadataSource {
    fn collect_snapshot(&self) -> Result<RawWindowsSnapshot, SourceError>;
}

/// Deterministic in-memory metadata source for offline testing.
#[derive(Clone, Debug)]
pub struct InMemoryWindowsSource {
    snapshot: RawWindowsSnapshot,
}

impl InMemoryWindowsSource {
    pub fn new(snapshot: RawWindowsSnapshot) -> Self {
        Self { snapshot }
    }
}

impl WindowsMetadataSource for InMemoryWindowsSource {
    fn collect_snapshot(&self) -> Result<RawWindowsSnapshot, SourceError> {
        Ok(self.snapshot.clone())
    }
}
