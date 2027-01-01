//! # Transport::Manifest::Entry::Policy::Backpressure::ImplDefault: Default is no backpressure policy

impl Default for super::PolicyBackpressureRow {

	fn default() -> Self {
		Self {
			Mode:super::super::super::Vocabulary::BackpressureMode::VocabularyBackpressureMode::None,

			Capacity:0,
		}
	}
}
