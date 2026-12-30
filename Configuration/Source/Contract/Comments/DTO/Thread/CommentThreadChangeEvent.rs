//! # Comments::DTO::Thread::CommentThreadChangeEvent: The threads added, removed and changed by one comment-thread event

/// The threads added, removed and changed by one comment-thread event.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// The threads added.
	pub Added:Vec<super::CommentThread::Struct>,

	/// The threads removed.
	pub Removed:Vec<super::CommentThread::Struct>,

	/// The threads whose state changed.
	pub Changed:Vec<super::CommentThread::Struct>,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
