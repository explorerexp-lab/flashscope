//! Offline-testable macOS storage discovery (`FS-008`).
//! Parses synthetic Disk Arbitration, IOKit, and APFS metadata without live OS calls.

pub mod events;
pub mod output;
pub mod parser;
pub mod raw;
pub mod safety;
pub mod topology;

use events::{MacOsDeviceEvent, MacOsSessionTracker};
use output::MacOsDiscoveryOutput;
use parser::{ParseError, validate_snapshot};
use raw::{MacOsMetadataSource, SourceError};
use safety::observe_safety;
use topology::resolve_topology;

/// Errors returned by the macOS discovery pipeline.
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

/// Run the full offline macOS discovery pipeline from an injected `MacOsMetadataSource`.
pub fn discover_macos_topology(
    source: &dyn MacOsMetadataSource,
    tracker: &mut MacOsSessionTracker,
) -> Result<MacOsDiscoveryOutput, DiscoveryError> {
    let raw = source.collect_snapshot()?;
    if raw.events_lost {
        tracker.apply_event(&MacOsDeviceEvent::EventsLost { dropped_count: 1 });
    }

    let parsed = validate_snapshot(&raw)?;
    let topology = resolve_topology(&parsed);
    let safety = observe_safety(&topology, tracker.rescan_required());

    Ok(MacOsDiscoveryOutput {
        topology,
        safety,
        sessions: tracker.sessions().clone(),
        generation: tracker.generation(),
        rescan_required: tracker.rescan_required(),
    })
}
