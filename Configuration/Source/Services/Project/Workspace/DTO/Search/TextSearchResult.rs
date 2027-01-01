//! # Workspace::DTO::Search::TextSearchResult: One text-search result

/// One text-search result.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SearchTextSearchResult {
	/// The URI of the matching file.
	#[serde(rename = "uri", alias = "uRI")]
	pub URI: String,

	/// The match range.
	pub Range: Option<Value>,

	/// The preview text.
	pub Preview: Option<Value>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;
