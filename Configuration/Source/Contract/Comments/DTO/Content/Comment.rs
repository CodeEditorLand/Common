//! # Comments::DTO::Content::Comment: One comment in a thread

/// One comment in a thread.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ContentComment {
	/// The comment's body, as markdown or plain text.
	pub Body: String,

	/// The comment's author.
	pub Author:
		super::CommentAuthorInformation::ContentCommentAuthorInformation,

	/// The comment's mode.
	pub Mode: Option<super::super::Thread::CommentMode::ThreadCommentMode>,

	/// The comment's context value.
	pub ContextValue: Option<String>,

	/// The comment's label.
	pub Label: Option<String>,

	/// The comment's timestamp.
	pub Timestamp: Option<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
