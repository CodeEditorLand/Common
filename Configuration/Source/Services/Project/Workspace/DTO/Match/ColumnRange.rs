//! # Workspace::DTO::Match::ColumnRange: ColumnRange

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MatchColumnRange {

	/// Zero-based UTF-8 character offset where the match starts.
	pub Start:u64,

	/// Zero-based UTF-8 character offset where the match ends.
	pub End:u64,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
