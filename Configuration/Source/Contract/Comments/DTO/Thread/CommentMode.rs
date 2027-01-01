//! # Comments::DTO::Thread::CommentMode: Whether a comment is being edited or previewed

/// Whether a comment is being edited or previewed.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ThreadCommentMode {

	/// Editing mode.
	Editing = 0,

	/// Preview mode.
	Preview = 1,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
