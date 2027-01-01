//! # Window::DTO::State::ColorTheme: The active colour theme

/// The active colour theme.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StateColorTheme {

	/// The theme kind.
	pub Kind:super::ColorThemeKind::StateColorThemeKind,

	/// The theme's display label.
	pub Label:String,

	/// The theme's identifier.
	#[serde(rename = "id", alias = "iD")]
	pub ID:String,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
