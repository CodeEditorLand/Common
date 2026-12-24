//! # Workspace::DTO::Search::TextSearchPreviewOptions: TextSearchPreviewOptions

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;
use crate::Utility::URLSerializationHelper;

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The maximum number of lines in the preview.
	pub MatchLines:u32,

	/// The maximum number of characters per line.
	pub CharsPerLine:u32,
}
