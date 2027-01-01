//! # Window::DTO::State::WindowState: The workbench window state

/// The workbench window state.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StateWindowState {

	/// Whether the window is focused.
	pub Focused:bool,

	/// Whether the window is active.
	pub Active:bool,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
