//! Synthetic macOS Disk Arbitration / IOKit hotplug events and session tracking.

use std::collections::BTreeMap;

/// Synthetic macOS hotplug event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MacOsDeviceEvent {
    DiskAppeared {
        bsd_name: String,
        io_registry_entry_id: u64,
        serial: Option<String>,
    },
    DiskDisappeared {
        bsd_name: String,
        io_registry_entry_id: u64,
    },
    MediaReplaced {
        bsd_name: String,
        new_registry_entry_id: u64,
        new_serial: Option<String>,
    },
    BsdNameReused {
        bsd_name: String,
        new_registry_entry_id: u64,
    },
    EventsLost {
        dropped_count: u64,
    },
}

/// Active macOS attachment session bound to a topology generation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MacOsAttachmentSession {
    pub session_id: String,
    pub generation: u64,
    pub bsd_name: String,
    pub io_registry_entry_id: u64,
    pub serial: Option<String>,
    pub valid: bool,
}

/// Tracks macOS attachment sessions across synthetic Disk Arbitration events.
#[derive(Clone, Debug, Default)]
pub struct MacOsSessionTracker {
    next_id: u64,
    global_generation: u64,
    rescan_required: bool,
    sessions: BTreeMap<String, MacOsAttachmentSession>,
}

impl MacOsSessionTracker {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            global_generation: 1,
            rescan_required: false,
            sessions: BTreeMap::new(),
        }
    }

    pub fn generation(&self) -> u64 {
        self.global_generation
    }

    pub fn rescan_required(&self) -> bool {
        self.rescan_required
    }

    pub fn sessions(&self) -> &BTreeMap<String, MacOsAttachmentSession> {
        &self.sessions
    }

    pub fn clear_rescan(&mut self) {
        self.rescan_required = false;
    }

    pub fn apply_event(&mut self, event: &MacOsDeviceEvent) {
        match event {
            MacOsDeviceEvent::DiskAppeared {
                bsd_name,
                io_registry_entry_id,
                serial,
            } => {
                if let Some(prev) = self.sessions.get_mut(bsd_name) {
                    prev.valid = false;
                }
                self.global_generation += 1;
                let session_id = format!("macos-sess-{}", self.next_id);
                self.next_id += 1;
                self.sessions.insert(
                    bsd_name.clone(),
                    MacOsAttachmentSession {
                        session_id,
                        generation: self.global_generation,
                        bsd_name: bsd_name.clone(),
                        io_registry_entry_id: *io_registry_entry_id,
                        serial: serial.clone(),
                        valid: true,
                    },
                );
            }
            MacOsDeviceEvent::DiskDisappeared {
                bsd_name,
                io_registry_entry_id,
            } => {
                self.global_generation += 1;
                if let Some(sess) = self.sessions.get_mut(bsd_name)
                    && sess.io_registry_entry_id == *io_registry_entry_id
                {
                    sess.valid = false;
                }
                self.rescan_required = true;
            }
            MacOsDeviceEvent::MediaReplaced {
                bsd_name,
                new_registry_entry_id,
                new_serial,
            } => {
                self.global_generation += 1;
                if let Some(prev) = self.sessions.get_mut(bsd_name) {
                    prev.valid = false;
                }
                let session_id = format!("macos-sess-{}", self.next_id);
                self.next_id += 1;
                self.sessions.insert(
                    bsd_name.clone(),
                    MacOsAttachmentSession {
                        session_id,
                        generation: self.global_generation,
                        bsd_name: bsd_name.clone(),
                        io_registry_entry_id: *new_registry_entry_id,
                        serial: new_serial.clone(),
                        valid: true,
                    },
                );
                self.rescan_required = true;
            }
            MacOsDeviceEvent::BsdNameReused {
                bsd_name,
                new_registry_entry_id,
            } => {
                self.global_generation += 1;
                if let Some(prev) = self.sessions.get_mut(bsd_name) {
                    prev.valid = false;
                }
                let session_id = format!("macos-sess-{}", self.next_id);
                self.next_id += 1;
                self.sessions.insert(
                    bsd_name.clone(),
                    MacOsAttachmentSession {
                        session_id,
                        generation: self.global_generation,
                        bsd_name: bsd_name.clone(),
                        io_registry_entry_id: *new_registry_entry_id,
                        serial: None,
                        valid: true,
                    },
                );
                self.rescan_required = true;
            }
            MacOsDeviceEvent::EventsLost { .. } => {
                self.global_generation += 1;
                for sess in self.sessions.values_mut() {
                    sess.valid = false;
                }
                self.rescan_required = true;
            }
        }
    }
}
