//! # Build::Increment::Value: Resolve the canonical `__INCREMENT__` value from the process environment

use std::{
	collections::HashMap,
	time::{SystemTime, UNIX_EPOCH},
};

/// Resolve the canonical `__INCREMENT__` value from the process environment.
pub fn Fn() -> String { super::Resolve::Fn(&std::env::vars().collect()) }
