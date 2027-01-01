//! # Workspace::DTO::Search::FindFiles2Options: Options for `workspace.findFiles2`

/// Options for `workspace.findFiles2`.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SearchFindFiles2Options {
	/// The exclude glob patterns.
	pub Exclude: Option<Vec<Value>>,

	/// Which exclude settings to follow.
	pub UseExcludeSettings:
		Option<super::ExcludeSettingOptions::SearchExcludeSettingOptions>,

	/// The maximum number of results.
	pub MaxResults: Option<usize>,

	/// Which ignore files to follow.
	pub UseIgnoreFiles: Option<Value>,

	/// Whether symlinks are followed.
	pub FollowSymlinks: Option<bool>,

	/// Whether glob matching is case-insensitive.
	pub CaseInsensitive: Option<bool>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;
