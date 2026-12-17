//! # Transport::Environment::PerformanceLevel: the performance requirement
//!
//! ## What this is
//!
//! The ordered performance requirement of a transport environment:
//! `Low` (1) through `Critical` (4).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is an enum; an unknown discriminant cannot be
//!   constructed by name.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Enum {
	Low = 1,

	Medium = 2,

	High = 3,

	Critical = 4,
}
