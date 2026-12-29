//! Platform-specific discovery output ready for integration with Codex's shared topology layer.

use crate::events::AttachmentSession;
use crate::safety::DeviceSafetyObservation;
use crate::topology::LinuxTopology;
use std::collections::BTreeMap;

/// Deterministic output of a Linux discovery pass.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveryOutput {
    pub topology: LinuxTopology,
    pub safety: BTreeMap<String, DeviceSafetyObservation>,
    pub sessions: BTreeMap<String, AttachmentSession>,
    pub generation: u64,
    pub rescan_required: bool,
}
