//! Offline-testable Windows storage discovery (`FS-009`).
//! Parses synthetic `PhysicalDriveN`, Volume GUID, `VOLUME_DISK_EXTENTS`,
//! `STORAGE_DEVICE_DESCRIPTOR`, and Storage Spaces metadata without live Win32 calls.

pub mod events;
pub mod output;
pub mod parser;
pub mod raw;
pub mod safety;
pub mod topology;

use events::{WindowsDeviceEvent, WindowsSessionTracker};
use output::WindowsDiscoveryOutput;
use parser::{ParseError, validate_snapshot};
use raw::{SourceError, WindowsMetadataSource};
use safety::observe_safety;
use topology::resolve_topology;

/// Errors returned by the Windows discovery pipeline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiscoveryError {
    Source(SourceError),
    Parse(ParseError),
}

impl From<SourceError> for DiscoveryError {
    fn from(value: SourceError) -> Self {
        Self::Source(value)
    }
}

impl From<ParseError> for DiscoveryError {
    fn from(value: ParseError) -> Self {
        Self::Parse(value)
    }
}

/// Run the full offline Windows discovery pipeline from an injected `WindowsMetadataSource`.
pub fn discover_windows_topology(
    source: &dyn WindowsMetadataSource,
    tracker: &mut WindowsSessionTracker,
) -> Result<WindowsDiscoveryOutput, DiscoveryError> {
    let raw = source.collect_snapshot()?;
    if raw.events_lost {
        tracker.apply_event(&WindowsDeviceEvent::EventsLost { dropped_count: 1 });
    }

    let parsed = validate_snapshot(&raw)?;
    let topology = resolve_topology(&parsed);
    let safety = observe_safety(&topology, tracker.rescan_required());

    Ok(WindowsDiscoveryOutput {
        topology,
        safety,
        sessions: tracker.sessions().clone(),
        generation: tracker.generation(),
        rescan_required: tracker.rescan_required(),
    })
}
