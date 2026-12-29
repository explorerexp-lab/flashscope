//! Synthetic Windows PnP / Configuration Manager hotplug events and session tracking.

use std::collections::BTreeMap;

/// Synthetic Windows hotplug / volume event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WindowsDeviceEvent {
    Attached {
        disk_number: u32,
        pnp_instance_id: String,
        volume_guid: String,
        drive_letter: Option<char>,
        serial: Option<String>,
    },
    Removed {
        disk_number: u32,
        pnp_instance_id: String,
    },
    MediaReplaced {
        disk_number: u32,
        pnp_instance_id: String,
        new_volume_guid: String,
        new_serial: Option<String>,
    },
    DriveLetterReused {
        letter: char,
        old_volume_guid: String,
        new_volume_guid: String,
        new_disk_number: u32,
    },
    VolumeGuidChanged {
        disk_number: u32,
        old_volume_guid: String,
        new_volume_guid: String,
    },
    EventsLost {
        dropped_count: u64,
    },
}

/// Active Windows attachment session bound to a topology generation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowsAttachmentSession {
    pub session_id: String,
    pub generation: u64,
    pub disk_number: u32,
    pub pnp_instance_id: String,
    pub volume_guid: String,
    pub drive_letter: Option<char>,
    pub serial: Option<String>,
    pub valid: bool,
}

/// Tracks Windows attachment sessions across synthetic PnP events.
#[derive(Clone, Debug, Default)]
pub struct WindowsSessionTracker {
    next_id: u64,
    global_generation: u64,
    rescan_required: bool,
    sessions: BTreeMap<u32, WindowsAttachmentSession>,
}

impl WindowsSessionTracker {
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

    pub fn sessions(&self) -> &BTreeMap<u32, WindowsAttachmentSession> {
        &self.sessions
    }

    pub fn clear_rescan(&mut self) {
        self.rescan_required = false;
    }

    /// Apply a synthetic Windows device event, incrementing generation and invalidating stale sessions.
    pub fn apply_event(&mut self, event: &WindowsDeviceEvent) {
        match event {
            WindowsDeviceEvent::Attached {
                disk_number,
                pnp_instance_id,
                volume_guid,
                drive_letter,
                serial,
            } => {
                if let Some(prev) = self.sessions.get_mut(disk_number) {
                    prev.valid = false;
                }
                self.global_generation += 1;
                let session_id = format!("win-sess-{}", self.next_id);
                self.next_id += 1;
                self.sessions.insert(
                    *disk_number,
                    WindowsAttachmentSession {
                        session_id,
                        generation: self.global_generation,
                        disk_number: *disk_number,
                        pnp_instance_id: pnp_instance_id.clone(),
                        volume_guid: volume_guid.clone(),
                        drive_letter: *drive_letter,
                        serial: serial.clone(),
                        valid: true,
                    },
                );
            }
            WindowsDeviceEvent::Removed {
                disk_number,
                pnp_instance_id,
            } => {
                self.global_generation += 1;
                if let Some(sess) = self.sessions.get_mut(disk_number)
                    && &sess.pnp_instance_id == pnp_instance_id
                {
                    sess.valid = false;
                }
                self.rescan_required = true;
            }
            WindowsDeviceEvent::MediaReplaced {
                disk_number,
                pnp_instance_id,
                new_volume_guid,
                new_serial,
            } => {
                self.global_generation += 1;
                let prev_letter = self
                    .sessions
                    .get_mut(disk_number)
                    .map(|s| {
                        s.valid = false;
                        s.drive_letter
                    })
                    .unwrap_or(None);
                let session_id = format!("win-sess-{}", self.next_id);
                self.next_id += 1;
                self.sessions.insert(
                    *disk_number,
                    WindowsAttachmentSession {
                        session_id,
                        generation: self.global_generation,
                        disk_number: *disk_number,
                        pnp_instance_id: pnp_instance_id.clone(),
                        volume_guid: new_volume_guid.clone(),
                        drive_letter: prev_letter,
                        serial: new_serial.clone(),
                        valid: true,
                    },
                );
                self.rescan_required = true;
            }
            WindowsDeviceEvent::DriveLetterReused {
                letter,
                old_volume_guid,
                new_volume_guid,
                new_disk_number,
            } => {
                self.global_generation += 1;
                for sess in self.sessions.values_mut() {
                    if sess.volume_guid == *old_volume_guid || sess.drive_letter == Some(*letter) {
                        sess.valid = false;
                    }
                }
                let session_id = format!("win-sess-{}", self.next_id);
                self.next_id += 1;
                self.sessions.insert(
                    *new_disk_number,
                    WindowsAttachmentSession {
                        session_id,
                        generation: self.global_generation,
                        disk_number: *new_disk_number,
                        pnp_instance_id: String::new(),
                        volume_guid: new_volume_guid.clone(),
                        drive_letter: Some(*letter),
                        serial: None,
                        valid: true,
                    },
                );
                self.rescan_required = true;
            }
            WindowsDeviceEvent::VolumeGuidChanged {
                disk_number,
                old_volume_guid,
                new_volume_guid,
            } => {
                self.global_generation += 1;
                if let Some(sess) = self.sessions.get_mut(disk_number)
                    && &sess.volume_guid == old_volume_guid
                {
                    sess.valid = false;
                    sess.volume_guid = new_volume_guid.clone();
                }
                self.rescan_required = true;
            }
            WindowsDeviceEvent::EventsLost { .. } => {
                self.global_generation += 1;
                for sess in self.sessions.values_mut() {
                    sess.valid = false;
                }
                self.rescan_required = true;
            }
        }
    }
}
