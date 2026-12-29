//! Windows-specific discovery output ready for integration with Codex's shared topology layer.

use crate::events::WindowsAttachmentSession;
use crate::safety::VolumeSafetyObservation;
use crate::topology::WindowsTopology;
use std::collections::BTreeMap;

/// Deterministic output of a Windows discovery pass.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowsDiscoveryOutput {
    pub topology: WindowsTopology,
    pub safety: BTreeMap<String, VolumeSafetyObservation>,
    pub sessions: BTreeMap<u32, WindowsAttachmentSession>,
    pub generation: u64,
    pub rescan_required: bool,
}
