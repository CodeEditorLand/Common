//! # Workspace::DTO::Match::FileMatch: All matches for one file, keyed by its `file://` URI

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;
use crate::Utility::URLSerializationHelper;

/// All matches for one file, keyed by its `file://` URI.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// URI of the matched file.
	pub Resource:String,

	/// Matches found in the file.
	pub Matches:Vec<super::TextMatch::Struct>,
}
