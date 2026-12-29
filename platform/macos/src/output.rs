//! macOS discovery output ready for integration with Codex's shared topology layer.

use crate::events::MacOsAttachmentSession;
use crate::safety::MacOsSafetyObservation;
use crate::topology::MacOsTopology;
use std::collections::BTreeMap;

/// Deterministic output of a macOS discovery pass.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MacOsDiscoveryOutput {
    pub topology: MacOsTopology,
    pub safety: BTreeMap<String, MacOsSafetyObservation>,
    pub sessions: BTreeMap<String, MacOsAttachmentSession>,
    pub generation: u64,
    pub rescan_required: bool,
}
