//! Synthetic Linux hotplug device events and generation-tracked attachment sessions.

use crate::parser::MajorMinor;
use std::collections::BTreeMap;

/// Synthetic Linux udev / kernel hotplug event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinuxDeviceEvent {
    Attached {
        kname: String,
        syspath: String,
        dev: MajorMinor,
        serial: Option<String>,
    },
    Removed {
        kname: String,
        syspath: String,
    },
    MediaReplaced {
        kname: String,
        syspath: String,
        new_serial: Option<String>,
    },
    PathReused {
        kname: String,
        new_syspath: String,
        new_dev: MajorMinor,
    },
    EventsLost {
        dropped_count: u64,
    },
}

/// Active attachment session bound to a topology generation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttachmentSession {
    pub session_id: String,
    pub generation: u64,
    pub kname: String,
    pub syspath: String,
    pub dev: MajorMinor,
    pub serial: Option<String>,
    pub valid: bool,
}

/// Tracks attachment sessions across synthetic Linux hotplug events.
#[derive(Clone, Debug, Default)]
pub struct SessionTracker {
    next_id: u64,
    global_generation: u64,
    rescan_required: bool,
    sessions: BTreeMap<String, AttachmentSession>,
}

impl SessionTracker {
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

    pub fn sessions(&self) -> &BTreeMap<String, AttachmentSession> {
        &self.sessions
    }

    pub fn clear_rescan(&mut self) {
        self.rescan_required = false;
    }

    /// Apply a synthetic event, incrementing generation and invalidating stale sessions on loss/swap.
    pub fn apply_event(&mut self, event: &LinuxDeviceEvent) {
        match event {
            LinuxDeviceEvent::Attached {
                kname,
                syspath,
                dev,
                serial,
            } => {
                if let Some(prev) = self.sessions.get_mut(kname) {
                    prev.valid = false;
                }
                self.global_generation += 1;
                let id = format!("linux-sess-{}", self.next_id);
                self.next_id += 1;
                self.sessions.insert(
                    kname.clone(),
                    AttachmentSession {
                        session_id: id,
                        generation: self.global_generation,
                        kname: kname.clone(),
                        syspath: syspath.clone(),
                        dev: *dev,
                        serial: serial.clone(),
                        valid: true,
                    },
                );
            }
            LinuxDeviceEvent::Removed { kname, syspath } => {
                self.global_generation += 1;
                if let Some(sess) = self.sessions.get_mut(kname)
                    && &sess.syspath == syspath
                {
                    sess.valid = false;
                }
                self.rescan_required = true;
            }
            LinuxDeviceEvent::MediaReplaced {
                kname,
                syspath,
                new_serial,
            } => {
                self.global_generation += 1;
                if let Some(prev) = self.sessions.get_mut(kname) {
                    prev.valid = false;
                    let dev = prev.dev;
                    let id = format!("linux-sess-{}", self.next_id);
                    self.next_id += 1;
                    self.sessions.insert(
                        kname.clone(),
                        AttachmentSession {
                            session_id: id,
                            generation: self.global_generation,
                            kname: kname.clone(),
                            syspath: syspath.clone(),
                            dev,
                            serial: new_serial.clone(),
                            valid: true,
                        },
                    );
                }
                self.rescan_required = true;
            }
            LinuxDeviceEvent::PathReused {
                kname,
                new_syspath,
                new_dev,
            } => {
                self.global_generation += 1;
                if let Some(prev) = self.sessions.get_mut(kname) {
                    prev.valid = false;
                }
                let id = format!("linux-sess-{}", self.next_id);
                self.next_id += 1;
                self.sessions.insert(
                    kname.clone(),
                    AttachmentSession {
                        session_id: id,
                        generation: self.global_generation,
                        kname: kname.clone(),
                        syspath: new_syspath.clone(),
                        dev: *new_dev,
                        serial: None,
                        valid: true,
                    },
                );
                self.rescan_required = true;
            }
            LinuxDeviceEvent::EventsLost { .. } => {
                self.global_generation += 1;
                for sess in self.sessions.values_mut() {
                    sess.valid = false;
                }
                self.rescan_required = true;
            }
        }
    }
}
