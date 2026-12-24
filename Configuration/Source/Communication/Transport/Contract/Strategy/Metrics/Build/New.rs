//! # Transport::Strategy::Metrics::New: Struct method

use crate::Transport::Strategy::Breaker;

use super::super::Struct;

impl Struct {
	/// Creates a new, empty metrics container.
	pub fn New() -> Self { Self::default() }
}
