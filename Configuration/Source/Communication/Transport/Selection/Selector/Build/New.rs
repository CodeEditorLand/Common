//! # Transport::Selector::Build::New: creates a new TransportSelector with default settings

impl super::super::SelectionSelectorRow {
	/// Creates a new `TransportSelector` with default settings.
	pub fn New() -> Self {
		Self {
			EnvironmentDetector: Box::new(Type::Default::TypeDefault),

			PriorityOrder: Self::DefaultPriorityOrder(),
		}
	}
}

use crate::Transport::Type;
