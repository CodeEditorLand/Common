//! # Workspace::DTO::Search::SearchOptions: Options common to file and text search

/// Options common to file and text search.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SearchSearchOptions {
	/// The root folder to search within.
	pub Folder: String,

	/// The include glob patterns.
	pub Includes: Vec<String>,

	/// The exclude glob patterns.
	pub Excludes: Vec<String>,

	/// Whether ignore files are respected.
	pub UseIgnoreFiles: bool,

	/// Whether symlinks are followed.
	pub FollowSymlinks: bool,

	/// Whether global ignore files are respected.
	pub UseGlobalIgnoreFiles: bool,

	/// Whether parent-directory ignore files are respected.
	pub UseParentIgnoreFiles: bool,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;
