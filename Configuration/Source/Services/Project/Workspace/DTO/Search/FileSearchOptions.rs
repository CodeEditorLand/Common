//! # Workspace::DTO::Search::FileSearchOptions: Options for one file search

/// Options for one file search.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SearchFileSearchOptions {

	/// The shared search options.
	pub Search:super::super::Shared::SearchOptions::SearchSearchOptions,

	/// The maximum number of results.
	pub MaxResults:Option<u32>,

	/// The opaque session key.
	pub Session:Option<Value>,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
