//! # Build::Dev::Provider::Parse: Parse a provided boolean environment value

use std::collections::HashMap;

/// Parse a provided boolean environment value.
pub(super) fn Fn(super::Value::Fn:&str) -> Option<bool> {
	match super::Value::Fn.trim() {
		"true" => Some(true),

		"false" => Some(false),

		_ => None,
	}
}
