//! # Workspace::DTO::Match::CaptureGroup: CaptureGroup

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;
use crate::Utility::URLSerializationHelper;

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// One-based capture group index (group 0 is the whole match).
	pub Index:usize,

	/// Zero-based UTF-8 character offset where the group starts.
	pub Start:u64,

	/// Zero-based UTF-8 character offset where the group ends.
	pub End:u64,
}
