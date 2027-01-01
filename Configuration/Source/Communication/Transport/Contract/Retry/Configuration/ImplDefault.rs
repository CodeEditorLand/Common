//! # Transport::Retry::Configuration::Default: Struct implementation

impl Default for RetryConfigurationRow {
	fn default() -> Self {
		Self {
			BaseDelay: Duration::from_millis(100),

			JitterEnabled: true,

			MaximumAttempts: 3,

			MaximumDelay: Duration::from_secs(10),
		}
	}
}

use std::time::Duration;

use super::RetryConfigurationRow;
