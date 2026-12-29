//! Embedded simulation inputs. Names are exact identifiers, never paths.
use flashscope_core::summary::{self, Evidence, Source, Summary, parse_count};
use serde::{Deserialize, Deserializer};

macro_rules! cases {
    ($($name:literal),+ $(,)?) => {
        pub const CASES: &[(&str, &str)] = &[
            $(($name, include_str!(concat!("../../../fixtures/", $name, ".json")))),+
        ];
    }
}
cases!(
    "alias",
    "blocked",
    "corruption",
    "missing",
    "partial",
    "read-error",
    "unknown",
    "verified"
);

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    UnknownCase,
    InvalidJson,
    UnsupportedVersion,
    WrongSource,
    InvalidEvidence(summary::Error),
}

impl From<summary::Error> for Error {
    fn from(error: summary::Error) -> Self {
        Self::InvalidEvidence(error)
    }
}

// A plain Option field also accepts an absent key. Explicitly require the key.
fn nullable<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    Option::<String>::deserialize(d)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Wire {
    schema_version: u64,
    source: String,
    operation: String,
    state: String,
    #[serde(deserialize_with = "nullable")]
    reported_bytes: Option<String>,
    #[serde(deserialize_with = "nullable")]
    planned_bytes: Option<String>,
    verified_bytes: String,
    mismatch_bytes: String,
    findings: Vec<String>,
    verdict: String,
}

/// Decode one complete fixture object. Never promote an observed record to a simulation.
pub fn decode(json: &str) -> Result<Summary, Error> {
    if !json.trim_start().starts_with('{') {
        return Err(Error::InvalidJson);
    }
    let wire: Wire = serde_json::from_str(json).map_err(|_| Error::InvalidJson)?;
    if wire.schema_version != 1 {
        return Err(Error::UnsupportedVersion);
    }
    if wire.source != Source::Fixture.as_str() {
        return Err(Error::WrongSource);
    }
    let evidence = Evidence {
        source: Source::Fixture,
        operation: wire.operation.parse()?,
        state: wire.state.parse()?,
        reported_bytes: wire
            .reported_bytes
            .as_deref()
            .map(parse_count)
            .transpose()?,
        planned_bytes: wire.planned_bytes.as_deref().map(parse_count).transpose()?,
        verified_bytes: parse_count(&wire.verified_bytes)?,
        mismatch_bytes: parse_count(&wire.mismatch_bytes)?,
        findings: wire
            .findings
            .iter()
            .map(|s| s.parse())
            .collect::<Result<_, _>>()?,
    };
    Ok(Summary::import(evidence, wire.verdict.parse()?)?)
}

/// Look up and validate an embedded case without accessing the filesystem.
pub fn load(name: &str) -> Result<Summary, Error> {
    let (_, json) = CASES
        .iter()
        .find(|(key, _)| *key == name)
        .ok_or(Error::UnknownCase)?;
    decode(json)
}
