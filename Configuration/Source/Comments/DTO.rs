//! # Comments::DTO: comment data transfer objects
//!
//! ## Contract
//!
//! - `CommentMode`, `CommentThreadState`,
//!   `CommentThreadCollapsibleState` and `CommentThreadApplicability`:
//!   fixed discriminant enums mirroring VS Code's comment enums.
//! - `CommentAuthorInformation`, `Comment`, `CommentThread` and
//!   `CommentThreadUpdate`: serializable shapes for the `comments`
//!   namespace, fields serialised `camelCase`.
//! - `CommentThreadChangeEvent`: the added, removed and changed threads of one
//!   `comments.onDidChangeCommentThreads` notification.
//! - `MUST NOT` renumber the enums: Cocoon reads the discriminants as a wire
//!   contract (mechanism: `#[repr(u8)]` and fixed assignments).
//! - Refuses an unknown discriminant on deserialization (mechanism: serde
//!   enum deserialization).
//!
//! ## Limits
//!
//! - Does not validate comment body markdown or thread ranges: those stay
//!   opaque `Value`s or plain strings.
//! - Does not model events; they cross the Sky event channel.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Whether a comment is being edited or previewed.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CommentMode {
	/// Editing mode.
	Editing = 0,

	/// Preview mode.
	Preview = 1,
}

/// Whether a comment thread is resolved.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CommentThreadState {
	/// The thread is unresolved.
	Unresolved = 0,

	/// The thread is resolved.
	Resolved = 1,
}

/// Whether a comment thread is collapsed.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CommentThreadCollapsibleState {
	/// Collapsed.
	Collapsed = 0,

	/// Expanded.
	Expanded = 1,
}

/// Whether a comment thread applies to the current or an outdated document
/// state.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CommentThreadApplicability {
	/// Applies to the current state.
	Current = 0,

	/// Applies to an outdated state.
	Outdated = 1,
}

/// The author of a comment.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CommentAuthorInformation {
	/// The author's display name.
	pub Name:String,

	/// The author's optional avatar URI.
	pub IconPath:Option<String>,
}

/// One comment in a thread.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
	/// The comment's body, as markdown or plain text.
	pub Body:String,

	/// The comment's author.
	pub Author:CommentAuthorInformation,

	/// The comment's mode.
	pub Mode:Option<CommentMode>,

	/// The comment's context value.
	pub ContextValue:Option<String>,

	/// The comment's label.
	pub Label:Option<String>,

	/// The comment's timestamp.
	pub Timestamp:Option<String>,
}

/// One comment thread.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CommentThread {
	/// The thread's URI.
	pub URI:String,

	/// The thread's range, opaque because it is a document range DTO.
	pub Range:Value,

	/// The thread's comments.
	pub Comments:Vec<Comment>,

	/// Whether the thread is collapsible.
	pub CollapsibleState:Option<CommentThreadCollapsibleState>,

	/// Whether the thread is resolved.
	pub State:Option<CommentThreadState>,

	/// The thread's applicability.
	pub Applicability:Option<CommentThreadApplicability>,

	/// The thread's context value.
	pub ContextValue:Option<String>,

	/// The thread's label.
	pub Label:Option<String>,
}

/// The fields an update may change on a comment thread.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CommentThreadUpdate {
	/// The replacement range.
	pub Range:Option<Value>,

	/// The replacement comments.
	pub Comments:Option<Vec<Comment>>,

	/// The replacement collapsible state.
	pub CollapsibleState:Option<CommentThreadCollapsibleState>,

	/// The replacement resolved state.
	pub State:Option<CommentThreadState>,

	/// The replacement applicability.
	pub Applicability:Option<CommentThreadApplicability>,

	/// The replacement context value.
	pub ContextValue:Option<String>,

	/// The replacement label.
	pub Label:Option<String>,
}

/// The threads added, removed and changed by one comment-thread event.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CommentThreadChangeEvent {
	/// The threads added.
	pub Added:Vec<CommentThread>,

	/// The threads removed.
	pub Removed:Vec<CommentThread>,

	/// The threads whose state changed.
	pub Changed:Vec<CommentThread>,
}
