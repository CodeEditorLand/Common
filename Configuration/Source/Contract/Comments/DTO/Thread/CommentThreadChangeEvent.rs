//! # Comments::DTO::Thread::CommentThreadChangeEvent: The threads added, removed and changed by one comment-thread event

/// The threads added, removed and changed by one comment-thread event.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ThreadCommentThreadChangeEvent {
	/// The threads added.
	pub Added: Vec<super::CommentThread::ThreadCommentThread>,

	/// The threads removed.
	pub Removed: Vec<super::CommentThread::ThreadCommentThread>,

	/// The threads whose state changed.
	pub Changed: Vec<super::CommentThread::ThreadCommentThread>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
