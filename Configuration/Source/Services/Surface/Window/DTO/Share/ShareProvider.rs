//! # Window::DTO::Share::ShareProvider: One share provider's metadata

/// One share provider's metadata.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ShareShareProvider {
	/// The provider's unique identifier.
	#[serde(rename = "id", alias = "iD")]
	pub ID: String,

	/// The provider's display label.
	pub Label: String,

	/// The provider's ordering priority.
	pub Priority: i32,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;
