//! # Workspace::DTO::Search::TextSearchQuery: The parameters of one text-search query

/// The parameters of one text-search query.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SearchTextSearchQuery {
	/// The text pattern to search for.
	pub Pattern: String,

	/// Whether the pattern may match multiple lines.
	pub IsMultiline: Option<bool>,

	/// Whether the pattern is a regular expression.
	pub IsRegExp: Option<bool>,

	/// Whether the search is case-sensitive.
	pub IsCaseSensitive: Option<bool>,

	/// Whether only whole-word matches are returned.
	pub IsWordMatch: Option<bool>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;
