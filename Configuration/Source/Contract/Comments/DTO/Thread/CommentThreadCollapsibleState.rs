//! # Comments::DTO::Thread::CommentThreadCollapsibleState: Whether a comment thread is collapsed

/// Whether a comment thread is collapsed.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ThreadCommentThreadCollapsibleState {

	/// Collapsed.
	Collapsed = 0,

	/// Expanded.
	Expanded = 1,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
