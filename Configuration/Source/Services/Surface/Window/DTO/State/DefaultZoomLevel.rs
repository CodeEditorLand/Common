//! # Window::DTO::State::DefaultZoomLevel: Default zoom level used when `ZoomLevel` is absent from serialized input

/// Default zoom level used when `ZoomLevel` is absent from serialized input.
pub(super) fn Fn() -> f64 { 0.0 }

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
