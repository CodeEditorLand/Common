//! # Build::Dev::Provider::Value: Resolve `__DEV__` from the process environment

/// Provider::Resolve::Fn `__DEV__` from the process environment.
pub fn Fn() -> bool { super::Resolve::Fn(&std::env::vars().collect()) }

use std::collections::HashMap;
