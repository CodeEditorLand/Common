//! # Window::DTO::State::ColorThemeKind: the kind of the active colour theme, matching VS Code's `ColorThemeKind`

/// The kind of the active colour theme, matching VS Code's
/// `ColorThemeKind`.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum StateColorThemeKind {
	/// A light theme.
	Light = 1,

	/// A dark theme.
	Dark = 2,

	/// A high-contrast theme.
	HighContrast = 3,

	/// A light high-contrast theme.
	HighContrastLight = 4,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;
