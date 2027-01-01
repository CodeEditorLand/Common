//! # Transport::Strategy::Code::RecommendedRetryDelayMilliseconds: Enum method

impl StrategyCodeEnum {

	/// Returns the recommended retry delay in milliseconds for this error.
	pub fn RecommendedRetryDelayMilliseconds(&self) -> u64 {
		match self {
			StrategyCodeEnum::ConnectionFailed => 1000,

			StrategyCodeEnum::Timeout => 500,

			StrategyCodeEnum::RateLimited => 2000,

			StrategyCodeEnum::RemoteError => 300,

			_ => 0,
		}
	}
}

use serde::{Deserialize, Serialize};

use super::StrategyCodeEnum;
