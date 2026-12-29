//! Raw synthetic Linux storage metadata and collector dependency-injection port.
//! No live `/sys` or `/proc` reads occur in this crate.

use std::collections::BTreeMap;

/// Error returned when a metadata source fails to supply a snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceError {
    pub message: String,
}

/// Raw representation of one `/sys/class/block/<kname>` entry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RawSysfsBlock {
    pub kname: String,
    pub syspath: String,
    pub dev: String,
    pub size_sectors: String,
    pub ro: String,
    pub removable: String,
    pub bus: Option<String>,
    pub serial: Option<String>,
    pub wwn: Option<String>,
    pub model: Option<String>,
    pub vendor: Option<String>,
    pub partition_parent: Option<String>,
    pub partition_index: Option<u32>,
    pub dm_uuid: Option<String>,
    pub dm_name: Option<String>,
    pub md_level: Option<String>,
    pub slaves: Vec<String>,
    pub holders: Vec<String>,
    pub uevent_props: BTreeMap<String, String>,
}

/// Complete synthetic Linux metadata snapshot.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RawLinuxSnapshot {
    pub sysfs_blocks: Vec<RawSysfsBlock>,
    pub mountinfo_text: String,
    pub swaps_text: String,
    pub events_lost: bool,
}

/// Dependency-injection port for Linux metadata collection.
/// Future native collectors implement this trait without altering parsing or topology logic.
pub trait MetadataSource {
    fn collect_snapshot(&self) -> Result<RawLinuxSnapshot, SourceError>;
}

/// Deterministic in-memory metadata source for offline testing.
#[derive(Clone, Debug)]
pub struct InMemoryMetadataSource {
    snapshot: RawLinuxSnapshot,
}

impl InMemoryMetadataSource {
    pub fn new(snapshot: RawLinuxSnapshot) -> Self {
        Self { snapshot }
    }
}

impl MetadataSource for InMemoryMetadataSource {
    fn collect_snapshot(&self) -> Result<RawLinuxSnapshot, SourceError> {
        Ok(self.snapshot.clone())
    }
}
