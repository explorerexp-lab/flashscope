//! Pure, panic-free parsers and validators for synthetic macOS storage metadata.

use crate::raw::{
    RawApfsContainer, RawApfsPhysicalStore, RawApfsVolume, RawMacOsDisk, RawMacOsSnapshot,
};

/// Parsed BSD disk identifier (`diskN`, `diskNsM`, `diskNsMsK`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct BsdIdentifier {
    pub disk: u32,
    pub slice: Option<u32>,
    pub subslice: Option<u32>,
}

/// macOS storage transport protocol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MacOsProtocol {
    Usb,
    Thunderbolt,
    Usb4,
    Nvme,
    Pci,
    Sata,
    Sd,
    AppleFabric,
    DiskImage,
    Unknown,
}

/// APFS volume role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApfsRole {
    System,
    Data,
    Preboot,
    Recovery,
    Vm,
    Snapshot,
    None,
    Unknown,
}

/// Explicit SMART telemetry availability on macOS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmartAvailability {
    Supported,
    UnavailableUsbBridge,
    Unsupported,
    Unknown,
}

/// Explicit parser error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    InvalidBsdName(String),
    EmptyField(&'static str),
}

/// Parse `diskN`, `diskNsM`, or `diskNsMsK`.
pub fn parse_bsd_name(raw: &str) -> Result<BsdIdentifier, ParseError> {
    let trimmed = raw.trim();
    let rest = trimmed
        .strip_prefix("disk")
        .ok_or_else(|| ParseError::InvalidBsdName(raw.to_string()))?;
    if rest.is_empty() {
        return Err(ParseError::InvalidBsdName(raw.to_string()));
    }
    let parts: Vec<&str> = rest.split('s').collect();
    if parts.len() > 3
        || parts
            .iter()
            .any(|p| p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(ParseError::InvalidBsdName(raw.to_string()));
    }
    let disk = parts[0]
        .parse::<u32>()
        .map_err(|_| ParseError::InvalidBsdName(raw.to_string()))?;
    let slice = if parts.len() >= 2 {
        Some(
            parts[1]
                .parse::<u32>()
                .map_err(|_| ParseError::InvalidBsdName(raw.to_string()))?,
        )
    } else {
        None
    };
    let subslice = if parts.len() == 3 {
        Some(
            parts[2]
                .parse::<u32>()
                .map_err(|_| ParseError::InvalidBsdName(raw.to_string()))?,
        )
    } else {
        None
    };
    Ok(BsdIdentifier {
        disk,
        slice,
        subslice,
    })
}

pub fn parse_protocol(raw: &str) -> MacOsProtocol {
    match raw.trim().to_ascii_lowercase().as_str() {
        "usb" => MacOsProtocol::Usb,
        "thunderbolt" => MacOsProtocol::Thunderbolt,
        "usb4" => MacOsProtocol::Usb4,
        "nvme" => MacOsProtocol::Nvme,
        "pci" | "pcie" => MacOsProtocol::Pci,
        "sata" | "ahci" => MacOsProtocol::Sata,
        "sd" | "secure digital" => MacOsProtocol::Sd,
        "apple fabric" | "applefabric" => MacOsProtocol::AppleFabric,
        "disk image" | "diskimage" => MacOsProtocol::DiskImage,
        _ => MacOsProtocol::Unknown,
    }
}

pub fn parse_apfs_role(raw: &str) -> ApfsRole {
    match raw.trim().to_ascii_lowercase().as_str() {
        "system" => ApfsRole::System,
        "data" => ApfsRole::Data,
        "preboot" => ApfsRole::Preboot,
        "recovery" => ApfsRole::Recovery,
        "vm" => ApfsRole::Vm,
        "snapshot" => ApfsRole::Snapshot,
        "" | "none" => ApfsRole::None,
        _ => ApfsRole::Unknown,
    }
}

pub fn parse_smart_availability(raw: &str, protocol: MacOsProtocol) -> SmartAvailability {
    match raw.trim().to_ascii_lowercase().as_str() {
        "supported" | "verified" => SmartAvailability::Supported,
        "unavailable_usb_bridge" | "not_supported_usb" => SmartAvailability::UnavailableUsbBridge,
        "unsupported" | "not supported" => {
            if protocol == MacOsProtocol::Usb {
                SmartAvailability::UnavailableUsbBridge
            } else {
                SmartAvailability::Unsupported
            }
        }
        _ => {
            if protocol == MacOsProtocol::Usb {
                SmartAvailability::UnavailableUsbBridge
            } else {
                SmartAvailability::Unknown
            }
        }
    }
}

/// Validated macOS disk record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedMacOsDisk {
    pub raw: RawMacOsDisk,
    pub bsd_id: BsdIdentifier,
    pub protocol: MacOsProtocol,
    pub smart: SmartAvailability,
}

/// Validated APFS volume record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedApfsVolume {
    pub raw: RawApfsVolume,
    pub bsd_id: BsdIdentifier,
    pub roles: Vec<ApfsRole>,
}

/// Validated macOS snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedMacOsSnapshot {
    pub disks: Vec<ParsedMacOsDisk>,
    pub apfs_stores: Vec<RawApfsPhysicalStore>,
    pub apfs_containers: Vec<RawApfsContainer>,
    pub apfs_volumes: Vec<ParsedApfsVolume>,
    pub events_lost: bool,
}

/// Validate a complete `RawMacOsSnapshot`.
pub fn validate_snapshot(raw: &RawMacOsSnapshot) -> Result<ParsedMacOsSnapshot, ParseError> {
    let mut disks = Vec::with_capacity(raw.disks.len());
    for d in &raw.disks {
        let bsd_id = parse_bsd_name(&d.bsd_name)?;
        if let Some(parent) = &d.parent_bsd_name {
            let _ = parse_bsd_name(parent)?;
        }
        let protocol = parse_protocol(&d.protocol);
        let smart = parse_smart_availability(&d.smart_status, protocol);
        disks.push(ParsedMacOsDisk {
            raw: d.clone(),
            bsd_id,
            protocol,
            smart,
        });
    }

    for s in &raw.apfs_stores {
        let _ = parse_bsd_name(&s.store_bsd_name)?;
        let _ = parse_bsd_name(&s.container_bsd_name)?;
        let _ = parse_bsd_name(&s.backing_partition_bsd_name)?;
    }

    for c in &raw.apfs_containers {
        let _ = parse_bsd_name(&c.container_bsd_name)?;
        if c.container_uuid.trim().is_empty() {
            return Err(ParseError::EmptyField("container_uuid"));
        }
        for ps in &c.physical_store_bsds {
            let _ = parse_bsd_name(ps)?;
        }
    }

    let mut apfs_volumes = Vec::with_capacity(raw.apfs_volumes.len());
    for v in &raw.apfs_volumes {
        let bsd_id = parse_bsd_name(&v.volume_bsd_name)?;
        let _ = parse_bsd_name(&v.container_bsd_name)?;
        let roles = v.roles.iter().map(|r| parse_apfs_role(r)).collect();
        apfs_volumes.push(ParsedApfsVolume {
            raw: v.clone(),
            bsd_id,
            roles,
        });
    }

    Ok(ParsedMacOsSnapshot {
        disks,
        apfs_stores: raw.apfs_stores.clone(),
        apfs_containers: raw.apfs_containers.clone(),
        apfs_volumes,
        events_lost: raw.events_lost,
    })
}
