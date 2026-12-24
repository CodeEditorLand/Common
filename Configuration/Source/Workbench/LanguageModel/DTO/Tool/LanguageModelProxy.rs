//! # LanguageModel::DTO::Tool::LanguageModelProxy: One language-model proxy returned by a proxy provider

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One language-model proxy returned by a proxy provider.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The proxy's URI.
	pub URI:String,

	/// The proxy's key.
	pub Key:String,
}
