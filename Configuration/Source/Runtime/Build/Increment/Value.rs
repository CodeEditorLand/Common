//! # Build::Increment::Value: Resolve the canonical `__INCREMENT__` value from the process environment

/// Resolve the canonical `__INCREMENT__` value from the process environment.
pub fn Fn() -> String { super::Resolve::Fn(&std::env::vars().collect()) }

use std::{
	collections::HashMap,
	time::{SystemTime, UNIX_EPOCH},
};
