//! # Localization::DTO::Locale: One selectable UI locale

/// One selectable UI locale.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DTOLocale {
	/// The locale identifier (for example `en`, `de`).
	#[serde(rename = "id", alias = "iD")]
	pub ID: String,

	/// The locale's display label.
	pub Label: String,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
