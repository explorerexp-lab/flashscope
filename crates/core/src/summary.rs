//! Summary v1. The wire adapter must reject duplicate/unknown keys and wrong
//! JSON types before constructing these fields. No I/O or device discovery.
use std::str::FromStr;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    UnknownToken(&'static str),
    InvalidCount,
    DuplicateFinding,
    InvalidInspection,
    InvalidPlan,
    CoverageOverflow,
    ExceedsPlan,
    InvalidFinding,
    RefusedWithEvidence,
    VerdictConflict { computed: Verdict },
}

macro_rules! tokens {
    ($name:ident { $($variant:ident => $wire:literal),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $($variant),+ }

        impl FromStr for $name {
            type Err = Error;
            fn from_str(s: &str) -> Result<Self, Error> {
                match s {
                    $($wire => Ok(Self::$variant),)+
                    _ => Err(Error::UnknownToken(stringify!($name))),
                }
            }
        }

        impl $name {
            pub fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $wire),+ }
            }
        }
    }
}

tokens!(Source { Fixture => "fixture", Observed => "observed" });
tokens!(Operation { Inspect => "inspect", Verify => "verify" });
tokens!(State {
    Completed => "completed", Cancelled => "cancelled", Failed => "failed",
    Interrupted => "interrupted", Refused => "refused"
});
tokens!(Finding {
    TelemetryUnavailable => "telemetry_unavailable", DataMismatch => "data_mismatch",
    AddressAlias => "address_alias", ReadError => "read_error", MissingPayload => "missing_payload"
});
tokens!(Verdict {
    Unsafe => "unsafe", Attention => "attention", Incomplete => "incomplete",
    Unknown => "unknown", PassedScope => "passed_scope"
});

/// Decode a canonical ASCII decimal byte count without floating-point conversion.
pub fn parse_count(s: &str) -> Result<u64, Error> {
    if s.len() > 20 || (s.len() > 1 && s.starts_with('0')) || !s.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(Error::InvalidCount);
    }
    s.parse().map_err(|_| Error::InvalidCount)
}

#[derive(Debug, Clone)]
pub struct Evidence {
    pub source: Source,
    pub operation: Operation,
    pub state: State,
    pub reported_bytes: Option<u64>,
    pub planned_bytes: Option<u64>,
    pub verified_bytes: u64,
    pub mismatch_bytes: u64,
    pub findings: Vec<Finding>,
}

/// Only constructed after validation. The result cannot be edited independently.
#[derive(Debug)]
pub struct Summary {
    evidence: Evidence,
    verdict: Verdict,
}

impl Summary {
    pub fn evidence(&self) -> &Evidence {
        &self.evidence
    }
    pub fn verdict(&self) -> Verdict {
        self.verdict
    }

    /// An imported verdict is an assertion to check, never the source of truth.
    pub fn import(evidence: Evidence, claimed: Verdict) -> Result<Self, Error> {
        let result = evidence.evaluate()?;
        if result.verdict != claimed {
            return Err(Error::VerdictConflict {
                computed: result.verdict,
            });
        }
        Ok(result)
    }
}

impl Evidence {
    pub fn evaluate(self) -> Result<Summary, Error> {
        self.validate()?;
        let verdict = self.reduce();
        Ok(Summary {
            evidence: self,
            verdict,
        })
    }

    fn validate(&self) -> Result<(), Error> {
        use Finding::*;
        for (index, code) in self.findings.iter().enumerate() {
            if self.findings[..index].contains(code) {
                return Err(Error::DuplicateFinding);
            }
        }
        let covered = self
            .verified_bytes
            .checked_add(self.mismatch_bytes)
            .ok_or(Error::CoverageOverflow)?;
        if self.state == State::Refused && (covered != 0 || !self.findings.is_empty()) {
            return Err(Error::RefusedWithEvidence);
        }
        match self.operation {
            Operation::Inspect => {
                if self.planned_bytes.is_some()
                    || covered != 0
                    || self.findings.iter().any(|f| *f != TelemetryUnavailable)
                {
                    return Err(Error::InvalidInspection);
                }
            }
            Operation::Verify => {
                let plan = self.planned_bytes.ok_or(Error::InvalidPlan)?;
                if plan == 0 || self.reported_bytes.is_some_and(|size| plan > size) {
                    return Err(Error::InvalidPlan);
                }
                if covered > plan {
                    return Err(Error::ExceedsPlan);
                }
                if self.findings.contains(&TelemetryUnavailable)
                    || self.findings.contains(&DataMismatch) != (self.mismatch_bytes > 0)
                    || (self.findings.contains(&MissingPayload) && covered == plan)
                {
                    return Err(Error::InvalidFinding);
                }
            }
        }
        Ok(())
    }

    fn reduce(&self) -> Verdict {
        if self.mismatch_bytes > 0 || self.findings.contains(&Finding::AddressAlias) {
            Verdict::Unsafe
        } else if self.findings.contains(&Finding::ReadError) {
            Verdict::Attention
        } else if self.state != State::Completed {
            Verdict::Incomplete
        } else if self.operation == Operation::Inspect {
            Verdict::Unknown
        } else if self.planned_bytes == Some(self.verified_bytes) {
            Verdict::PassedScope
        } else {
            Verdict::Incomplete
        }
    }
}
