//! # Workspace::DTO::Search::TextSearchOptions: Options for one text search

/// Options for one text search.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SearchTextSearchOptions {
	/// The shared search options.
	pub Search: super::super::Shared::SearchOptions::SearchSearchOptions,

	/// The maximum number of results.
	pub MaxResults: u32,

	/// The preview-size options.
	pub PreviewOptions:
		Option<super::TextSearchPreviewOptions::SearchTextSearchPreviewOptions>,

	/// The maximum file size in bytes.
	pub MaxFileSize: Option<u64>,

	/// The encoding to interpret files with.
	pub Encoding: Option<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;
