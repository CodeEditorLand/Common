//! # Build::Dev::Provider::Parse: Parse a provided boolean environment value

/// Parse a provided boolean environment value.
pub(in crate::Runtime::Build::Dev) fn Fn(Value:&str) -> Option<bool> {

	match Value.trim() {
		"true" => Some(true),

		"false" => Some(false),

		_ => None,
	}
}

use std::collections::HashMap;
