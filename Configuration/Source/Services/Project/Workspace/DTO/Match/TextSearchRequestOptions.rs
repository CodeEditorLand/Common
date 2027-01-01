//! # Workspace::DTO::Match::TextSearchRequestOptions: The `search:textSearch` provider-request options wire shape

/// The `search:textSearch` provider-request options wire shape.
///
/// Distinct from the trait-level `TextSearchOptions::SearchTextSearchOptions`:
/// this mirrors the Mountain `SearchProvider` request payload, including
/// pagination, context lines and the Land-internal correlation fields.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MatchTextSearchRequestOptions {
	/// Glob patterns to include; one string or an array of strings.
	#[serde(
		default,
		deserialize_with = "super::DeGlobList::Fn",
		skip_serializing_if = "Option::is_none"
	)]
	pub Include: Option<Vec<String>>,

	/// Glob patterns to exclude; one string or an array of strings.
	#[serde(
		default,
		deserialize_with = "super::DeGlobList::Fn",
		skip_serializing_if = "Option::is_none"
	)]
	pub Exclude: Option<Vec<String>>,

	/// Maximum number of file matches to return.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub MaxResults: Option<usize>,

	/// Files to skip before returning `MaxResults`.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Offset: Option<usize>,

	/// Whether hidden files and directories are searched.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub IncludeHidden: Option<bool>,

	/// Whether symlinks are followed.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub FollowSymlinks: Option<bool>,

	/// Skip files larger than this many bytes.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub MaxFileSize: Option<u64>,

	/// Stop the walk after this many milliseconds.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub TimeoutMs: Option<u64>,

	/// Context lines shown before a match.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub BeforeContext: Option<usize>,

	/// Context lines shown after a match.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub AfterContext: Option<usize>,

	/// Land-internal search id for cooperative cancellation.
	#[serde(
		default,
		rename = "__searchId",
		alias = "searchID",
		skip_serializing_if = "Option::is_none"
	)]
	pub SearchID: Option<u64>,

	/// Land-internal correlation id echoed on progress events.
	#[serde(
		default,
		rename = "clientID",
		alias = "clientId",
		skip_serializing_if = "Option::is_none"
	)]
	pub ClientID: Option<String>,

	/// Explicit folder roots to search instead of the workspace folders.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub Folders: Option<Vec<String>>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;
