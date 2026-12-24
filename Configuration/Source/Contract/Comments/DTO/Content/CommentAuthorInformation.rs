//! # Comments::DTO::Content::CommentAuthorInformation: The author of a comment

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The author of a comment.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The author's display name.
	pub Name:String,

	/// The author's optional avatar URI.
	pub IconPath:Option<String>,
}
