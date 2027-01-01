//! # LanguageModel::DTO::Tool::LanguageModelProxy: One language-model proxy returned by a proxy provider

/// One language-model proxy returned by a proxy provider.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ToolLanguageModelProxy {

	/// The proxy's URI.
	#[serde(rename = "uri", alias = "uRI")]
	pub URI:String,

	/// The proxy's key.
	pub Key:String,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
