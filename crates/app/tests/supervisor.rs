use flashscope_app::{Error, Event, Phase, Signal::*, Simulator};
use flashscope_core::summary::{State, Verdict};

fn setup() -> Simulator {
    let mut sim = Simulator::default();
    sim.start(1, "reader-a", 4).unwrap();
    sim
}

fn event(sequence: u64, signal: flashscope_app::Signal) -> Event {
    Event {
        job: 1,
        sequence,
        elapsed_ms: sequence * 5,
        signal,
    }
}

fn progress(verified: u64) -> Event {
    event(
        1,
        Progress {
            verified,
            mismatched: 0,
        },
    )
}

#[test]
fn terminal_snapshot_requires_end_and_drain() {
    let mut sim = setup();
    sim.accept(progress(4)).unwrap();
    sim.accept(progress(4)).unwrap();
    assert_eq!(sim.events(1).unwrap().len(), 1);
    assert!(sim.summary(1).is_none());
    sim.accept(event(2, End)).unwrap();
    assert!(sim.summary(1).is_none());
    sim.accept(event(3, Drained)).unwrap();
    sim.accept(event(3, Drained)).unwrap();
    assert_eq!(sim.accept(event(4, Cancel)), Err(Error::Finished));
    assert_eq!(sim.summary(1).unwrap().verdict(), Verdict::PassedScope);
}

#[test]
fn crash_before_commit_never_passes() {
    let mut sim = setup();
    for signal in [
        Progress {
            verified: 4,
            mismatched: 0,
        },
        End,
        Drained,
    ] {
        let restored = Simulator::recover(sim.checkpoint());
        assert_eq!(restored.phase(1), Some(Phase::Finished(State::Interrupted)));
        assert_eq!(restored.summary(1).unwrap().verdict(), Verdict::Incomplete);
        sim.accept(event(sim.events(1).unwrap().len() as u64 + 1, signal))
            .unwrap();
    }
    assert_eq!(
        Simulator::recover(sim.checkpoint())
            .summary(1)
            .unwrap()
            .verdict(),
        Verdict::PassedScope
    );
}

#[test]
fn parent_lease_survives_cancellation_until_drained() {
    let mut sim = setup();
    assert_eq!(sim.start(2, "reader-a", 4), Err(Error::Busy));
    sim.start(3, "reader-b", 8).unwrap();
    sim.accept(event(1, Cancel)).unwrap();
    assert_eq!(sim.start(2, "reader-a", 4), Err(Error::Busy));
    sim.accept(event(2, Drained)).unwrap();
    assert_eq!(sim.start(1, "reader-a", 4), Err(Error::DuplicateJob));
    sim.start(2, "reader-a", 4).unwrap();
    assert_eq!(sim.phase(3), Some(Phase::Running));
}

#[test]
fn late_mismatch_survives_cancellation_and_recovery() {
    let mut sim = setup();
    sim.accept(event(1, Cancel)).unwrap();
    sim.accept(event(
        2,
        Progress {
            verified: 3,
            mismatched: 1,
        },
    ))
    .unwrap();
    let restored = Simulator::recover(sim.checkpoint());
    assert_eq!(restored.summary(1).unwrap().verdict(), Verdict::Unsafe);
    sim.accept(event(3, Drained)).unwrap();
    let report = sim.summary(1).unwrap();
    assert_eq!(report.evidence().state, State::Cancelled);
    assert_eq!(report.verdict(), Verdict::Unsafe);
}

#[test]
fn broken_streams_do_not_advance_counters_or_pass() {
    for (bad, error) in [
        (event(3, End), Error::Gap),
        (progress(3), Error::Conflict),
        (
            Event {
                elapsed_ms: 0,
                ..event(2, End)
            },
            Error::ClockRegression,
        ),
        (
            event(
                2,
                Progress {
                    verified: 2,
                    mismatched: 0,
                },
            ),
            Error::InvalidProgress,
        ),
        (
            event(
                2,
                Progress {
                    verified: u64::MAX,
                    mismatched: 1,
                },
            ),
            Error::InvalidProgress,
        ),
        (event(2, Drained), Error::InvalidTransition),
    ] {
        let mut sim = setup();
        sim.accept(progress(4)).unwrap();
        assert_eq!(sim.accept(bad), Err(error));
        sim.accept(event(2, Drained)).unwrap();
        let report = sim.summary(1).unwrap();
        assert_eq!(report.verdict(), Verdict::Incomplete);
        assert_eq!(report.evidence().verified_bytes, 4);
    }
}

#[test]
fn terminal_findings_outrank_incomplete_coverage() {
    for (signal, expected) in [
        (Alias, Verdict::Unsafe),
        (ReadError, Verdict::Attention),
        (Disconnected, Verdict::Incomplete),
        (End, Verdict::Incomplete),
    ] {
        let mut sim = setup();
        sim.accept(progress(1)).unwrap();
        sim.accept(event(2, signal)).unwrap();
        sim.accept(event(3, Drained)).unwrap();
        assert_eq!(sim.summary(1).unwrap().verdict(), expected);
    }
}
