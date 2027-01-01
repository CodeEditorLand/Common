//! # Transport::Manifest::Entry::Policy::Backpressure::Validate: validate the backpressure policy

impl super::PolicyBackpressureRow {

	/// Validate the backpressure policy: `None` has capacity zero; every
	/// buffering mode has a non-zero capacity.
	pub fn Validate(&self) -> Result<(), String> {
		match self.Mode {
			BackpressureMode::None => {
				if self.Capacity != 0 {
					return Err(format!(
						"backpressure mode None requires Capacity 0, got {}",

						self.Capacity
					));
				}
			},

			_ => {
				if self.Capacity == 0 {
					return Err(format!(
						"backpressure mode {:?} requires a non-zero Capacity",

						self.Mode
					));
				}
			},
		}

		Ok(())
	}
}

use super::super::super::Vocabulary::BackpressureMode::VocabularyBackpressureMode as BackpressureMode;
