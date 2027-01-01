//! # Workspace::DTO::Search::ExcludeSettingOptions: Which exclude settings `findFiles2` follows

/// Which exclude settings `findFiles2` follows.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SearchExcludeSettingOptions {

	/// Do not use any exclude settings.
	None = 1,

	/// Use the `files.exclude` setting.
	FilesExclude = 2,

	/// Use the `files.exclude` and `search.exclude` settings.
	SearchAndFilesExclude = 3,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
