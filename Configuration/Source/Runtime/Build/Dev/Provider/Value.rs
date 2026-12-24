//! # Build::Dev::Provider::Value: Resolve `__DEV__` from the process environment

use std::collections::HashMap;

/// Provider::Resolve::Fn `__DEV__` from the process environment.
pub fn Fn() -> bool { super::Resolve::Fn(&std::env::vars().collect()) }
