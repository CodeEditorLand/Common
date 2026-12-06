//! # Transport::Environment::ReliabilityLevel: the reliability requirement
//!
//! Exports: `Enum`.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Enum {
	Low = 1,

	Medium = 2,

	High = 3,

	Critical = 4,
}

/// Transport selection constraints.
