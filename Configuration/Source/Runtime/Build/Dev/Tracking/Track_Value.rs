//! # Build::Dev::Tracking::Track_Value: Resolve `__TRACK_DISPOSABLES__` from the process environment

use std::collections::HashMap;

/// Provider::Resolve::Fn `__TRACK_DISPOSABLES__` from the process environment.
pub fn Fn() -> bool { super::Track::Fn(&std::env::vars().collect()) }
