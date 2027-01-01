//! # Comments::DTO::Thread::CommentThreadState: Whether a comment thread is resolved

/// Whether a comment thread is resolved.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ThreadCommentThreadState {

	/// The thread is unresolved.
	Unresolved = 0,

	/// The thread is resolved.
	Resolved = 1,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
