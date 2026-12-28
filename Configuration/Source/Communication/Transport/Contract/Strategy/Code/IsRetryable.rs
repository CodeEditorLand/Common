//! # Transport::Strategy::Code::IsRetryable: Enum method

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

use serde::{Deserialize, Serialize};

use super::Enum;
