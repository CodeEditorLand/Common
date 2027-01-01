//! # Transport::Selector::Build::WithDetector: creates a new TransportSelector with custom environment detector

impl super::super::SelectionSelectorRow {
	/// Creates a new `TransportSelector` with custom environment detector.
	pub fn WithDetector(
		Detector: Box<dyn Type::Detector::TypeDetector + Send + Sync>,
	) -> Self {
		Self {
			EnvironmentDetector: Detector,

			PriorityOrder: Self::DefaultPriorityOrder(),
		}
	}
}

use crate::Transport::Type;
