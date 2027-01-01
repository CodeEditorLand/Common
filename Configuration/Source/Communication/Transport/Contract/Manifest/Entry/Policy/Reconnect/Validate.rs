//! # Transport::Manifest::Entry::Policy::Reconnect::Validate: validate the reconnect policy

impl super::PolicyReconnect {

	/// Validate the reconnect policy: enabled rows have attempts and delay;
	/// disabled rows have neither.
	pub fn Validate(&self) -> Result<(), String> {
		if self.Enabled {
			if self.MaxAttempts == 0 {
				return Err(
					"reconnect enabled requires MaxAttempts greater than zero"
						.to_string(),
				);
			}

			if self.DelayMilliseconds == 0 {
				return Err(
					"reconnect enabled requires DelayMilliseconds greater than \
					 zero"
					.to_string(),
				);
			}
		} else if self.MaxAttempts != 0 || self.DelayMilliseconds != 0 {
			return Err("reconnect disabled requires MaxAttempts 0 and \
				 DelayMilliseconds 0"
				.to_string());
		}

		Ok(())
	}
}
