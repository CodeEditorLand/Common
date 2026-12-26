//! # Transport::Selector::Build::New: creates a new TransportSelector with default settings

impl super::super::Struct {

	/// Creates a new `TransportSelector` with default settings.
	pub fn New() -> Self {
		Self {
			EnvironmentDetector:Box::new(Type::Default::Struct),

			PriorityOrder:Self::DefaultPriorityOrder(),
		}
	}
}

use crate::Transport::Type;
