//! # Localization::DTO::Bundle: One localization bundle

/// One localization bundle.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DTOBundle {

	/// The bundle's message map, keyed by message key.
	pub Contents:Value,

	/// The bundle file's URI, when the bundle has one.
	#[serde(rename = "uri", alias = "uRI")]
	pub URI:Option<String>,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
