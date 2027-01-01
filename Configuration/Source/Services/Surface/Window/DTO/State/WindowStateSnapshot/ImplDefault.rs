//! # Window::DTO::State::WindowStateSnapshot::ImplDefault: default main-window state
//!
//! ## Contract
//!
//! - `default()` starts focused and active, not fullscreen, with zoom `0.0`.

impl Default for StateWindowStateSnapshot {
	/// The main window starts focused and active with no fullscreen or zoom.
	fn default() -> Self {
		Self {
			IsFocused: true,

			IsActive: true,

			IsFullScreen: false,

			ZoomLevel: 0.0,
		}
	}
}

use super::StateWindowStateSnapshot;
