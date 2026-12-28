//! # Transport::Error::RateLimited: Struct method

/// Convenience constructors for common transport errors.
impl Struct {

	/// Rate limited error: too many requests.
	pub fn RateLimited(RetryAfterMilliseconds:u64) -> Self {
		let mut Error =
			Self::New(Code::Enum::RateLimited, "Rate limit exceeded")
				.WithContext(
					"retry_after_ms",

					&RetryAfterMilliseconds.to_string(),
				);

		Error.Context.insert(
			"retry_after".to_string(),

			format!("{}ms", RetryAfterMilliseconds),
		);

		Error
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::super::Struct;
