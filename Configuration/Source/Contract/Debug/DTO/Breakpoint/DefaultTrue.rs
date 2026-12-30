//! # Debug::DTO::Breakpoint::DefaultTrue: Default `Enabled` flag used when `enabled` is absent from serialized input

/// Default `Enabled` flag used when `enabled` is absent from serialized input.
pub(super) fn Fn() -> bool { true }

use serde::{Deserialize, Serialize};

use serde_json::Value;
