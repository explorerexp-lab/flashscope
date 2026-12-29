//! Pure, panic-free parsers and validators for synthetic Windows storage metadata.

use crate::raw::{RawPhysicalDisk, RawStoragePool, RawVolume, RawWindowsSnapshot};

/// Storage bus type from `STORAGE_DEVICE_DESCRIPTOR.BusType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BusType {
    Usb,
    Nvme,
    Sata,
    Sd,
    Mmc,
    Spaces,
    Virtual,
    FileBackedVirtual,
    Unknown,
}

/// Partition role classification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartitionRole {
    Data,
    EfiSystem,
    Recovery,
    Msr,
    Boot,
    System,
    Unknown,
}

/// Validated extent with checked end offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParsedExtent {
    pub disk_number: u32,
    pub starting_offset: u64,
    pub extent_length: u64,
    pub end_offset: u64,
}

/// Validated physical disk descriptor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedDisk {
    pub raw: RawPhysicalDisk,
    pub path_disk_number: u32,
    pub bus: BusType,
}

/// Validated partition descriptor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedPartition {
    pub disk_number: u32,
    pub partition_number: u32,
    pub starting_offset: u64,
    pub partition_length: u64,
    pub role: PartitionRole,
}

/// Validated volume descriptor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedVolume {
    pub canonical_guid: String,
    pub mount_paths: Vec<String>,
    pub has_reparse_point: bool,
    pub filesystem: String,
    pub is_read_only: bool,
    pub bitlocker_protected: bool,
    pub size_bytes: u64,
    pub extents: Vec<ParsedExtent>,
}

/// Validated snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedWindowsSnapshot {
    pub disks: Vec<ParsedDisk>,
    pub partitions: Vec<ParsedPartition>,
    pub volumes: Vec<ParsedVolume>,
    pub storage_pools: Vec<RawStoragePool>,
    pub windows_system_root: String,
    pub pagefile_paths: Vec<String>,
    pub events_lost: bool,
}

/// Explicit parser error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    InvalidPhysicalDrivePath(String),
    DiskNumberMismatch { expected: u32, path_number: u32 },
    InvalidVolumeGuid(String),
    InvalidDriveLetter(String),
    ExtentOverflow { offset: u64, length: u64 },
    EmptyWindowsSystemRoot,
}

/// Parse `\\.\PhysicalDriveN` into disk number `N`.
pub fn parse_physical_drive_number(raw: &str) -> Result<u32, ParseError> {
    let trimmed = raw.trim();
    let prefix = r"\\.\physicaldrive";
    if trimmed.len() <= prefix.len() {
        return Err(ParseError::InvalidPhysicalDrivePath(raw.to_string()));
    }
    let (head, tail) = trimmed.split_at(prefix.len());
    if !head.eq_ignore_ascii_case(prefix) || !tail.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ParseError::InvalidPhysicalDrivePath(raw.to_string()));
    }
    tail.parse::<u32>()
        .map_err(|_| ParseError::InvalidPhysicalDrivePath(raw.to_string()))
}

/// Validate and normalize `\\?\Volume{8-4-4-4-12}\`.
pub fn parse_volume_guid(raw: &str) -> Result<String, ParseError> {
    let trimmed = raw.trim();
    let without_prefix = trimmed
        .strip_prefix(r"\\?\Volume{")
        .or_else(|| trimmed.strip_prefix(r"\\?\volume{"))
        .ok_or_else(|| ParseError::InvalidVolumeGuid(raw.to_string()))?;
    let body = without_prefix
        .strip_suffix("}\\")
        .or_else(|| without_prefix.strip_suffix('}'))
        .ok_or_else(|| ParseError::InvalidVolumeGuid(raw.to_string()))?;

    let groups: Vec<&str> = body.split('-').collect();
    if groups.len() != 5
        || groups[0].len() != 8
        || groups[1].len() != 4
        || groups[2].len() != 4
        || groups[3].len() != 4
        || groups[4].len() != 12
        || !groups
            .iter()
            .all(|g| g.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        return Err(ParseError::InvalidVolumeGuid(raw.to_string()));
    }

    Ok(format!(r"\\?\Volume{{{}}}\", body.to_ascii_lowercase()))
}

/// Extract an uppercase drive letter (`A`–`Z`) from a Windows path if it starts with `X:`.
pub fn parse_drive_letter(path: &str) -> Result<Option<char>, ParseError> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err(ParseError::InvalidDriveLetter(path.to_string()));
    }
    let bytes = trimmed.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' {
        let ch = bytes[0] as char;
        if ch.is_ascii_alphabetic() {
            return Ok(Some(ch.to_ascii_uppercase()));
        }
        return Err(ParseError::InvalidDriveLetter(path.to_string()));
    }
    Ok(None)
}

/// Checked addition for `DISK_EXTENT` `(StartingOffset + ExtentLength)`.
pub fn checked_extent_end(offset: u64, length: u64) -> Result<u64, ParseError> {
    offset
        .checked_add(length)
        .ok_or(ParseError::ExtentOverflow { offset, length })
}

/// Parse `BusType` string.
pub fn parse_bus_type(raw: &str) -> BusType {
    match raw.trim().to_ascii_lowercase().as_str() {
        "usb" | "bustypeusb" => BusType::Usb,
        "nvme" | "bustypenvme" => BusType::Nvme,
        "sata" | "ata" | "bustypesata" | "bustypeata" => BusType::Sata,
        "sd" | "bustypesd" => BusType::Sd,
        "mmc" | "bustypemmc" => BusType::Mmc,
        "spaces" | "bustypespaces" => BusType::Spaces,
        "virtual" | "bustypevirtual" => BusType::Virtual,
        "filebackedvirtual" | "bustypefilebackedvirtual" => BusType::FileBackedVirtual,
        _ => BusType::Unknown,
    }
}

/// Parse partition role string.
pub fn parse_partition_role(raw: &str) -> PartitionRole {
    match raw.trim().to_ascii_lowercase().as_str() {
        "data" | "basic" => PartitionRole::Data,
        "efi" | "esp" | "efi_system" => PartitionRole::EfiSystem,
        "recovery" | "winre" => PartitionRole::Recovery,
        "msr" => PartitionRole::Msr,
        "boot" => PartitionRole::Boot,
        "system" => PartitionRole::System,
        _ => PartitionRole::Unknown,
    }
}

/// Validate a complete `RawWindowsSnapshot` into a `ParsedWindowsSnapshot`.
pub fn validate_snapshot(raw: &RawWindowsSnapshot) -> Result<ParsedWindowsSnapshot, ParseError> {
    if raw.windows_system_root.trim().is_empty() {
        return Err(ParseError::EmptyWindowsSystemRoot);
    }
    let _ = parse_drive_letter(&raw.windows_system_root)?;

    let mut disks = Vec::with_capacity(raw.disks.len());
    for d in &raw.disks {
        let path_num = parse_physical_drive_number(&d.device_path)?;
        if path_num != d.disk_number {
            return Err(ParseError::DiskNumberMismatch {
                expected: d.disk_number,
                path_number: path_num,
            });
        }
        disks.push(ParsedDisk {
            raw: d.clone(),
            path_disk_number: path_num,
            bus: parse_bus_type(&d.bus_type),
        });
    }

    let mut partitions = Vec::with_capacity(raw.partitions.len());
    for p in &raw.partitions {
        let _ = checked_extent_end(p.starting_offset, p.partition_length)?;
        partitions.push(ParsedPartition {
            disk_number: p.disk_number,
            partition_number: p.partition_number,
            starting_offset: p.starting_offset,
            partition_length: p.partition_length,
            role: parse_partition_role(&p.role),
        });
    }

    let mut volumes = Vec::with_capacity(raw.volumes.len());
    for v in &raw.volumes {
        volumes.push(validate_volume(v)?);
    }

    Ok(ParsedWindowsSnapshot {
        disks,
        partitions,
        volumes,
        storage_pools: raw.storage_pools.clone(),
        windows_system_root: raw.windows_system_root.trim().to_string(),
        pagefile_paths: raw.pagefile_paths.clone(),
        events_lost: raw.events_lost,
    })
}

fn validate_volume(v: &RawVolume) -> Result<ParsedVolume, ParseError> {
    let canonical_guid = parse_volume_guid(&v.volume_guid)?;
    for mp in &v.mount_paths {
        let _ = parse_drive_letter(mp)?;
    }
    let mut extents = Vec::with_capacity(v.extents.len());
    for e in &v.extents {
        let end_offset = checked_extent_end(e.starting_offset, e.extent_length)?;
        extents.push(ParsedExtent {
            disk_number: e.disk_number,
            starting_offset: e.starting_offset,
            extent_length: e.extent_length,
            end_offset,
        });
    }
    Ok(ParsedVolume {
        canonical_guid,
        mount_paths: v.mount_paths.clone(),
        has_reparse_point: v.has_reparse_point,
        filesystem: v.filesystem.clone(),
        is_read_only: v.is_read_only,
        bitlocker_protected: v.bitlocker_protected,
        size_bytes: v.size_bytes,
        extents,
    })
}
