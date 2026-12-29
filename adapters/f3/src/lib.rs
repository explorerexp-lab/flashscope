//! Offline `f3write` and `f3read` parser and safety feasibility adapter (`FS-011`).
//! Never executes `f3write`, `f3read`, `f3probe`, `f3fix`, or `f3brew`.

pub mod feasibility;
pub mod parser;
pub mod types;

pub use feasibility::{F3SafetyAssessment, assess_f3_plan_feasibility};
pub use parser::{F3ParseError, parse_f3_size_to_bytes, parse_f3read_output, parse_f3write_output};
pub use types::{F3ByteMeasure, F3Outcome, F3ReadReport, F3WriteReport};
