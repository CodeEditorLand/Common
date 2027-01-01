//! # Workspace::DTO::Search::TextSearchPreviewOptions: TextSearchPreviewOptions

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SearchTextSearchPreviewOptions {

	/// The maximum number of lines in the preview.
	pub MatchLines:u32,

	/// The maximum number of characters per line.
	pub CharsPerLine:u32,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
