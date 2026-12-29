//! Deterministic, in-memory simulation of already planned verification jobs.
//! No hardware handles, clock access, or authority to initiate real work.
use flashscope_core::summary::{Evidence, Finding, Operation, Source, State, Summary};
use std::collections::BTreeMap;

pub type JobId = u64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Running,
    Draining(State),
    Finished(State),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signal {
    Progress { verified: u64, mismatched: u64 },
    ReadError,
    Alias,
    Cancel,
    Disconnected,
    End,
    Drained,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    pub job: JobId,
    pub sequence: u64,
    pub elapsed_ms: u64,
    pub signal: Signal,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidPlan,
    DuplicateJob,
    Busy,
    UnknownJob,
    Finished,
    Conflict,
    Gap,
    ClockRegression,
    InvalidProgress,
    InvalidTransition,
}

#[derive(Clone)]
struct Job {
    parent: String,
    phase: Phase,
    evidence: Evidence,
    events: Vec<Event>,
}

impl Job {
    fn apply(&mut self, event: Event) -> Result<(), Error> {
        use Signal::*;
        let next = self.events.len() as u64 + 1;
        if event.sequence < next {
            if event.sequence != 0 && self.events[event.sequence as usize - 1] == event {
                return Ok(());
            }
            return Err(Error::Conflict);
        }
        if matches!(self.phase, Phase::Finished(_)) {
            return Err(Error::Finished);
        }
        if event.sequence > next {
            return Err(Error::Gap);
        }
        if self
            .events
            .last()
            .is_some_and(|old| event.elapsed_ms < old.elapsed_ms)
        {
            return Err(Error::ClockRegression);
        }
        let e = &mut self.evidence;
        match (self.phase, event.signal) {
            (
                Phase::Running | Phase::Draining(_),
                Progress {
                    verified,
                    mismatched,
                },
            ) => {
                let total = verified
                    .checked_add(mismatched)
                    .ok_or(Error::InvalidProgress)?;
                if verified < e.verified_bytes
                    || mismatched < e.mismatch_bytes
                    || Some(total) > e.planned_bytes
                {
                    return Err(Error::InvalidProgress);
                }
                e.verified_bytes = verified;
                e.mismatch_bytes = mismatched;
                if mismatched > 0 {
                    if !e.findings.contains(&Finding::DataMismatch) {
                        e.findings.push(Finding::DataMismatch);
                    }
                    if matches!(
                        self.phase,
                        Phase::Running | Phase::Draining(State::Completed)
                    ) {
                        self.phase = Phase::Draining(State::Failed);
                    }
                }
            }
            (Phase::Running, End) => {
                self.phase = Phase::Draining(if Some(e.verified_bytes) == e.planned_bytes {
                    State::Completed
                } else {
                    State::Interrupted
                });
            }
            (Phase::Running | Phase::Draining(_), Alias | ReadError) => {
                let code = if event.signal == Alias {
                    Finding::AddressAlias
                } else {
                    Finding::ReadError
                };
                if !e.findings.contains(&code) {
                    e.findings.push(code);
                }
                self.phase = Phase::Draining(State::Failed);
            }
            (Phase::Running | Phase::Draining(_), Cancel) => {
                self.phase = Phase::Draining(State::Cancelled)
            }
            (Phase::Running | Phase::Draining(_), Disconnected) => {
                self.phase = Phase::Draining(State::Interrupted)
            }
            (Phase::Draining(state), Drained) => self.finish(state),
            _ => return Err(Error::InvalidTransition),
        }
        self.events.push(event);
        Ok(())
    }

    fn finish(&mut self, state: State) {
        self.evidence.state = state;
        self.phase = Phase::Finished(state);
    }
}

/// A checkpoint survives simulated worker loss only. No persistent storage.
pub struct Checkpoint(BTreeMap<JobId, Job>);

#[derive(Default)]
pub struct Simulator {
    jobs: BTreeMap<JobId, Job>,
}

impl Simulator {
    /// Synthetic parent keys stand for physical media, never file paths.
    pub fn start(&mut self, id: JobId, parent: &str, bytes: u64) -> Result<(), Error> {
        if parent.trim().is_empty() || bytes == 0 {
            return Err(Error::InvalidPlan);
        }
        if self.jobs.contains_key(&id) {
            return Err(Error::DuplicateJob);
        }
        if self
            .jobs
            .values()
            .any(|j| j.parent == parent && !matches!(j.phase, Phase::Finished(_)))
        {
            return Err(Error::Busy);
        }
        self.jobs.insert(
            id,
            Job {
                parent: parent.to_owned(),
                phase: Phase::Running,
                events: vec![],
                evidence: Evidence {
                    source: Source::Fixture,
                    operation: Operation::Verify,
                    state: State::Interrupted,
                    reported_bytes: None,
                    planned_bytes: Some(bytes),
                    verified_bytes: 0,
                    mismatch_bytes: 0,
                    findings: vec![],
                },
            },
        );
        Ok(())
    }

    pub fn accept(&mut self, event: Event) -> Result<(), Error> {
        let job = self.jobs.get_mut(&event.job).ok_or(Error::UnknownJob)?;
        let result = job.apply(event);
        // Never permit a clean retry to conceal a broken producer stream.
        if result.is_err() && !matches!(job.phase, Phase::Finished(_)) {
            job.phase = Phase::Draining(State::Interrupted);
        }
        result
    }

    pub fn phase(&self, id: JobId) -> Option<Phase> {
        Some(self.jobs.get(&id)?.phase)
    }

    pub fn events(&self, id: JobId) -> Option<&[Event]> {
        Some(&self.jobs.get(&id)?.events)
    }

    /// Partial counters never yield a publishable summary before drain confirmation.
    pub fn summary(&self, id: JobId) -> Option<Summary> {
        let job = self.jobs.get(&id)?;
        if !matches!(job.phase, Phase::Finished(_)) {
            return None;
        }
        job.evidence.clone().evaluate().ok()
    }

    pub fn checkpoint(&self) -> Checkpoint {
        Checkpoint(self.jobs.clone())
    }

    /// Synthetic worker termination is confirmed by the caller before restore.
    /// Never replay a pending completion as a successful terminal result.
    pub fn recover(mut checkpoint: Checkpoint) -> Self {
        for job in checkpoint.0.values_mut() {
            if !matches!(job.phase, Phase::Finished(_)) {
                job.finish(State::Interrupted);
            }
        }
        Self { jobs: checkpoint.0 }
    }
}
