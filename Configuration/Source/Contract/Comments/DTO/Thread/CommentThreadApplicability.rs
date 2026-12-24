//! # Comments::DTO::Thread::CommentThreadApplicability: Whether a comment thread applies to the current or an outdated document

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Whether a comment thread applies to the current or an outdated document
/// state.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Enum {
	/// Applies to the current state.
	Current = 0,

	/// Applies to an outdated state.
	Outdated = 1,
}
