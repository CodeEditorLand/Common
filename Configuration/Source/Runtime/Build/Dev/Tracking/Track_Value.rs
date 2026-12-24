//! # Build::Dev::Tracking::Track_Value: Resolve `__TRACK_DISPOSABLES__` from the process environment

/// Provider::Resolve::Fn `__TRACK_DISPOSABLES__` from the process environment.
pub fn Fn() -> bool { super::Track::Fn(&std::env::vars().collect()) }

use std::collections::HashMap;
