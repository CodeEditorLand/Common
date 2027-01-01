//! # Workspace::DTO::Search::FileSearchQuery: The parameters of one file-search query

/// The parameters of one file-search query.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SearchFileSearchQuery {

	/// The search pattern matched against file paths.
	pub Pattern:String,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
