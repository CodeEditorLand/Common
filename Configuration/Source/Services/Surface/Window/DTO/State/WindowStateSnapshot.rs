//! # Window::DTO::State::WindowStateSnapshot: The persisted main-window state wire shape

/// The persisted main-window state wire shape.
///
/// Mirrors the Mountain `ApplicationState::DTO::WindowStateDTO` payload:
/// focus, active, fullscreen and zoom. The main window starts focused and
/// active; `IsFullScreen` defaults to `false` and `ZoomLevel` to `0.0`.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StateWindowStateSnapshot {
	/// Whether the window currently has input focus.
	#[serde(default = "super::DefaultFocused::Fn")]
	pub IsFocused: bool,

	/// Whether the application window is active.
	#[serde(default = "super::DefaultActive::Fn")]
	pub IsActive: bool,

	/// Whether the window is in fullscreen mode.
	#[serde(default)]
	pub IsFullScreen: bool,

	/// Zoom level for content scaling.
	#[serde(default = "super::DefaultZoomLevel::Fn")]
	pub ZoomLevel: f64,
}

/// The `Default` implementation of `WindowStateSnapshot`.
pub mod ImplDefault;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;
