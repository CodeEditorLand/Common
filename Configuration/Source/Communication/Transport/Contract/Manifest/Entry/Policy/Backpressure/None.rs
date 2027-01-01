//! # Transport::Manifest::Entry::Policy::Backpressure::None: no backpressure policy

impl super::PolicyBackpressureRow {

	/// No backpressure policy.
	pub fn None() -> Self { Self::default() }
}
