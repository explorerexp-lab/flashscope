//! Offline-testable Linux storage discovery (`FS-007`).
//! Parses synthetic `/sys/class/block`, `/proc/self/mountinfo`, and `/proc/swaps` metadata,
//! resolves storage topology, records safety observations, and tracks hotplug sessions.
//! No live device access, no OS storage calls, and no unsafe code.

pub mod events;
pub mod output;
pub mod parser;
pub mod raw;
pub mod safety;
pub mod topology;

use events::{LinuxDeviceEvent, SessionTracker};
use output::DiscoveryOutput;
use parser::{ParseError, parse_mountinfo, parse_swaps, parse_sysfs_block};
use raw::{MetadataSource, SourceError};
use safety::observe_safety;
use topology::resolve_topology;

/// Errors returned by the Linux discovery pipeline.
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

/// Run the full offline Linux discovery pipeline from an injected `MetadataSource`.
pub fn discover_linux_topology(
    source: &dyn MetadataSource,
    tracker: &mut SessionTracker,
) -> Result<DiscoveryOutput, DiscoveryError> {
    let raw = source.collect_snapshot()?;
    if raw.events_lost {
        tracker.apply_event(&LinuxDeviceEvent::EventsLost { dropped_count: 1 });
    }

    let mut blocks = Vec::with_capacity(raw.sysfs_blocks.len());
    for block in &raw.sysfs_blocks {
        blocks.push(parse_sysfs_block(block)?);
    }
    let mounts = parse_mountinfo(&raw.mountinfo_text)?;
    let swaps = parse_swaps(&raw.swaps_text)?;

    let topology = resolve_topology(&blocks, &mounts, &swaps);
    let mut safety = observe_safety(&topology);
    if tracker.rescan_required() {
        for observation in safety.values_mut() {
            observation.flags.push(safety::SafetyFlag::RescanRequired);
            observation.s2_eligible = false;
        }
    }

    Ok(DiscoveryOutput {
        topology,
        safety,
        sessions: tracker.sessions().clone(),
        generation: tracker.generation(),
        rescan_required: tracker.rescan_required(),
    })
}
