//! # Transport::Retry::Configuration::Validate: Struct method

impl RetryConfigurationRow {

	/// Validates the retry timings.
	///
	/// # Errors
	///
	/// Returns a message when `MaximumAttempts` is zero, `BaseDelay` or
	/// `MaximumDelay` is zero, or `MaximumDelay` is below `BaseDelay`.
	pub fn Validate(&self) -> Result<(), String> {
		if self.MaximumAttempts == 0 {
			return Err(
				"maximum_attempts must be greater than zero".to_string()
			);
		}

		if self.BaseDelay.is_zero() {
			return Err("base_delay must be greater than zero".to_string());
		}

		if self.MaximumDelay.is_zero() {
			return Err("maximum_delay must be greater than zero".to_string());
		}

		if self.MaximumDelay < self.BaseDelay {
			return Err(format!(
				"maximum_delay ({:?}) is below base_delay ({:?})",

				self.MaximumDelay, self.BaseDelay
			));
		}

		Ok(())
	}
}

use std::time::Duration;

use super::RetryConfigurationRow;
