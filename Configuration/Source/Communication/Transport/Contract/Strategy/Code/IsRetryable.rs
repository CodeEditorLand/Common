//! # Transport::Strategy::Code::IsRetryable: Enum method

impl StrategyCodeEnum {

	/// Returns `true` if this error code is retryable.
	pub fn IsRetryable(&self) -> bool {
		matches!(
			self,

			StrategyCodeEnum::ConnectionFailed
				| StrategyCodeEnum::Timeout
				| StrategyCodeEnum::RateLimited
				| StrategyCodeEnum::RemoteError
		)
	}
}

use serde::{Deserialize, Serialize};

use super::StrategyCodeEnum;
