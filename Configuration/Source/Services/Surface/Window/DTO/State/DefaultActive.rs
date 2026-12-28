//! # Window::DTO::State::DefaultActive: Default active flag used when `IsActive` is absent from serialized input

/// Default active flag used when `IsActive` is absent from serialized input.
pub(super) fn Fn() -> bool { true }

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
