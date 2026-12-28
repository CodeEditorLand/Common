//! # Window::DTO::State::DefaultFocused: Default focus flag used when `IsFocused` is absent from serialized input

/// Default focus flag used when `IsFocused` is absent from serialized input.
pub(super) fn Fn() -> bool { true }

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
