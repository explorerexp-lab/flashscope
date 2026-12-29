//! Pure, panic-free parsers for synthetic `/sys/class/block`, `/proc/self/mountinfo`,
//! and `/proc/swaps` metadata.

use crate::raw::RawSysfsBlock;
use std::collections::BTreeMap;

/// Sector size in bytes used by Linux `/sys/class/block/<dev>/size`.
pub const LINUX_SECTOR_BYTES: u64 = 512;

/// Parsed kernel `major:minor` device number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MajorMinor {
    pub major: u32,
    pub minor: u32,
}

/// Device Mapper subsystem classification from `dm/uuid`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DmKind {
    None,
    Lvm,
    CryptLuks,
    Multipath,
    Other,
}

/// Parsed `/sys/class/block/<kname>` node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedBlockDevice {
    pub kname: String,
    pub syspath: String,
    pub dev: MajorMinor,
    pub size_bytes: u64,
    pub read_only: bool,
    pub removable: bool,
    pub bus: Option<String>,
    pub serial: Option<String>,
    pub wwn: Option<String>,
    pub model: Option<String>,
    pub vendor: Option<String>,
    pub partition_parent: Option<String>,
    pub partition_index: Option<u32>,
    pub dm_kind: DmKind,
    pub dm_name: Option<String>,
    pub md_level: Option<String>,
    pub slaves: Vec<String>,
    pub holders: Vec<String>,
    pub uevent_props: BTreeMap<String, String>,
}

/// Parsed `/proc/self/mountinfo` line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MountEntry {
    pub mount_id: u64,
    pub parent_id: u64,
    pub dev: MajorMinor,
    pub root: String,
    pub mount_point: String,
    pub fs_type: String,
    pub mount_source: String,
    pub writable: bool,
}

/// Parsed `/proc/swaps` entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwapEntry {
    pub filename: String,
    pub swap_type: String,
    pub size_kib: u64,
}

/// Explicit parser error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    EmptyField(&'static str),
    InvalidMajorMinor(String),
    InvalidInteger(&'static str, String),
    ByteOverflow(u64),
    MalformedMountinfoLine(usize),
    MalformedSwapLine(usize),
}

/// Parse `major:minor` into `MajorMinor` without panicking.
pub fn parse_major_minor(raw: &str) -> Result<MajorMinor, ParseError> {
    let trimmed = raw.trim();
    let Some((maj_s, min_s)) = trimmed.split_once(':') else {
        return Err(ParseError::InvalidMajorMinor(raw.to_string()));
    };
    if maj_s.is_empty()
        || min_s.is_empty()
        || !maj_s.bytes().all(|b| b.is_ascii_digit())
        || !min_s.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(ParseError::InvalidMajorMinor(raw.to_string()));
    }
    let major = maj_s
        .parse::<u32>()
        .map_err(|_| ParseError::InvalidMajorMinor(raw.to_string()))?;
    let minor = min_s
        .parse::<u32>()
        .map_err(|_| ParseError::InvalidMajorMinor(raw.to_string()))?;
    Ok(MajorMinor { major, minor })
}

/// Parse an unsigned 64-bit integer strictly (ASCII digits only).
pub fn parse_u64_strict(field: &'static str, raw: &str) -> Result<u64, ParseError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || !trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ParseError::InvalidInteger(field, raw.to_string()));
    }
    trimmed
        .parse::<u64>()
        .map_err(|_| ParseError::InvalidInteger(field, raw.to_string()))
}

/// Convert 512-byte Linux sectors to bytes using checked multiplication.
pub fn sectors_to_bytes(sectors: u64) -> Result<u64, ParseError> {
    sectors
        .checked_mul(LINUX_SECTOR_BYTES)
        .ok_or(ParseError::ByteOverflow(sectors))
}

/// Classify a Device Mapper `dm/uuid` prefix.
pub fn parse_dm_kind(dm_uuid: Option<&str>) -> DmKind {
    match dm_uuid.map(str::trim) {
        None | Some("") => DmKind::None,
        Some(u) if u.starts_with("LVM-") => DmKind::Lvm,
        Some(u) if u.starts_with("CRYPT-") => DmKind::CryptLuks,
        Some(u) if u.starts_with("mpath-") => DmKind::Multipath,
        Some(_) => DmKind::Other,
    }
}

/// Decode octal escape sequences used in `/proc/self/mountinfo` (e.g., `\040` for space).
pub fn unescape_mount_field(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\'
            && i + 3 < bytes.len()
            && (b'0'..=b'3').contains(&bytes[i + 1])
            && (b'0'..=b'7').contains(&bytes[i + 2])
            && (b'0'..=b'7').contains(&bytes[i + 3])
        {
            let val =
                ((bytes[i + 1] - b'0') << 6) | ((bytes[i + 2] - b'0') << 3) | (bytes[i + 3] - b'0');
            out.push(val);
            i += 4;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Parse synthetic `/sys/class/block/<kname>` metadata.
pub fn parse_sysfs_block(raw: &RawSysfsBlock) -> Result<ParsedBlockDevice, ParseError> {
    if raw.kname.trim().is_empty() {
        return Err(ParseError::EmptyField("kname"));
    }
    let dev = parse_major_minor(&raw.dev)?;
    let sectors = parse_u64_strict("size_sectors", &raw.size_sectors)?;
    let size_bytes = sectors_to_bytes(sectors)?;
    let read_only = parse_u64_strict("ro", &raw.ro)? != 0;
    let removable = parse_u64_strict("removable", &raw.removable)? != 0;

    Ok(ParsedBlockDevice {
        kname: raw.kname.trim().to_string(),
        syspath: raw.syspath.trim().to_string(),
        dev,
        size_bytes,
        read_only,
        removable,
        bus: raw.bus.clone(),
        serial: raw.serial.clone(),
        wwn: raw.wwn.clone(),
        model: raw.model.clone(),
        vendor: raw.vendor.clone(),
        partition_parent: raw.partition_parent.clone(),
        partition_index: raw.partition_index,
        dm_kind: parse_dm_kind(raw.dm_uuid.as_deref()),
        dm_name: raw.dm_name.clone(),
        md_level: raw.md_level.clone(),
        slaves: raw.slaves.clone(),
        holders: raw.holders.clone(),
        uevent_props: raw.uevent_props.clone(),
    })
}

/// Parse synthetic `/proc/self/mountinfo` text.
pub fn parse_mountinfo(text: &str) -> Result<Vec<MountEntry>, ParseError> {
    let mut entries = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let tokens: Vec<&str> = trimmed.split(' ').collect();
        let Some(sep) = tokens.iter().position(|t| *t == "-") else {
            return Err(ParseError::MalformedMountinfoLine(idx + 1));
        };
        if sep < 6 || sep + 3 >= tokens.len() {
            return Err(ParseError::MalformedMountinfoLine(idx + 1));
        }
        let mount_id = parse_u64_strict("mount_id", tokens[0])?;
        let parent_id = parse_u64_strict("parent_id", tokens[1])?;
        let dev = parse_major_minor(tokens[2])?;
        let root = unescape_mount_field(tokens[3]);
        let mount_point = unescape_mount_field(tokens[4]);
        let fs_type = tokens[sep + 1].to_string();
        let mount_source = unescape_mount_field(tokens[sep + 2]);

        let writable = |field: &str| {
            field.split(',').any(|v| v == "rw") && !field.split(',').any(|v| v == "ro")
        };
        entries.push(MountEntry {
            writable: writable(tokens[5]) && writable(tokens[sep + 3]),
            mount_id,
            parent_id,
            dev,
            root,
            mount_point,
            fs_type,
            mount_source,
        });
    }
    Ok(entries)
}

/// Parse synthetic `/proc/swaps` text.
pub fn parse_swaps(text: &str) -> Result<Vec<SwapEntry>, ParseError> {
    let mut entries = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || (idx == 0 && trimmed.starts_with("Filename")) {
            continue;
        }
        let cols: Vec<&str> = trimmed.split_whitespace().collect();
        if cols.len() < 5 {
            return Err(ParseError::MalformedSwapLine(idx + 1));
        }
        let size_kib = parse_u64_strict("swap_size_kib", cols[2])?;
        entries.push(SwapEntry {
            filename: cols[0].to_string(),
            swap_type: cols[1].to_string(),
            size_kib,
        });
    }
    Ok(entries)
}
