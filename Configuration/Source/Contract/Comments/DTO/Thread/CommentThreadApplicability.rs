//! # Comments::DTO::Thread::CommentThreadApplicability: whether a comment thread applies to the current or an outdated document state

/// Whether a comment thread applies to the current or an outdated document
/// state.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ThreadCommentThreadApplicability {
	/// Applies to the current state.
	Current = 0,

	/// Applies to an outdated state.
	Outdated = 1,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
