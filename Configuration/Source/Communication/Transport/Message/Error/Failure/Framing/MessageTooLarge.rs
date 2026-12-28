//! # Transport::Error::MessageTooLarge: Struct method

/// Convenience constructors for common transport errors.
impl Struct {

	/// Message too large error.
	pub fn MessageTooLarge(Size:usize, MaximumSize:usize) -> Self {
		Self::New(
			Code::Enum::MessageTooLarge,

			format!("Message size {} exceeds maximum {}", Size, MaximumSize),
		)
		.WithContext("size", &Size.to_string())
		.WithContext("max_size", &MaximumSize.to_string())
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::super::Struct;
