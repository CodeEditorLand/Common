//! # Workspace::DTO::Search::TextSearchComplete: Completion information for one text search

/// Completion information for one text search.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SearchTextSearchComplete {

	/// Whether the result limit was reached.
	pub LimitHit:bool,

	/// An optional message from the provider.
	pub Message:Option<String>,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
