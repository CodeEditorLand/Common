//! # Transport::Manifest::Entry::Policy::Backpressure::ImplDefault: Default is no backpressure policy

impl Default for super::Struct {

	fn default() -> Self {
		Self {
			Mode:super::super::super::Vocabulary::BackpressureMode::Enum::None,

			Capacity:0,
		}
	}
}
