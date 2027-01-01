//! # Transport::Retry::Configuration::FromConfigStructRef: Struct implementation

/// Project the shared transport configuration onto the retry view.
///
/// `Transport::Config` is the one place the numbers are declared; this type is
/// the retry strategy's view of them. The defaults above remain the standalone
/// fallback, so a caller that has no `Config` still gets a usable policy.
impl From<&crate::Transport::Config::MessageConfiguration>
	for RetryConfigurationRow
{
	fn from(Config: &crate::Transport::Config::MessageConfiguration) -> Self {
		Self {
			BaseDelay: Config.RetryBaseDelay,

			JitterEnabled: Config.RetryJitterEnabled,

			MaximumAttempts: Config.MaximumRetries,

			MaximumDelay: Config.RetryMaximumDelay,
		}
	}
}

use std::time::Duration;

use super::RetryConfigurationRow;
