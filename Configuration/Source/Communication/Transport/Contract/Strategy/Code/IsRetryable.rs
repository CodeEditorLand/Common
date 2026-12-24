//! # Transport::Strategy::Code::IsRetryable: Enum method

use serde::{Deserialize, Serialize};

use super::Enum;

impl Enum {
	/// Returns `true` if this error code is retryable.
	pub fn IsRetryable(&self) -> bool {
	matches!(
		self,
		Enum::ConnectionFailed
			| Enum::Timeout
			| Enum::RateLimited
			| Enum::RemoteError
	)
	}
}
