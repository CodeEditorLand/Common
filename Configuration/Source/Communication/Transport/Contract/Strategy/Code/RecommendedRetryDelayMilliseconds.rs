//! # Transport::Strategy::Code::RecommendedRetryDelayMilliseconds: Enum method

use serde::{Deserialize, Serialize};

use super::Enum;

impl Enum {
	/// Returns the recommended retry delay in milliseconds for this error.
	pub fn RecommendedRetryDelayMilliseconds(&self) -> u64 {
	match self {
		Enum::ConnectionFailed => 1000,

		Enum::Timeout => 500,

		Enum::RateLimited => 2000,

		Enum::RemoteError => 300,

		_ => 0,
	}
	}
}
