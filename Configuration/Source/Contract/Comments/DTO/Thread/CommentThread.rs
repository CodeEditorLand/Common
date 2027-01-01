//! # Comments::DTO::Thread::CommentThread: One comment thread

/// One comment thread.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ThreadCommentThread {

	/// The thread's URI.
	#[serde(rename = "uri", alias = "uRI")]
	pub URI:String,

	/// The thread's range, opaque because it is a document range DTO.
	pub Range:Value,

	/// The thread's comments.
	pub Comments:Vec<super::super::Content::Comment::ContentComment>,

	/// Whether the thread is collapsible.
	pub CollapsibleState:Option<super::CommentThreadCollapsibleState::ThreadCommentThreadCollapsibleState>,

	/// Whether the thread is resolved.
	pub State:Option<super::CommentThreadState::ThreadCommentThreadState>,

	/// The thread's applicability.
	pub Applicability:Option<super::CommentThreadApplicability::ThreadCommentThreadApplicability>,

	/// The thread's context value.
	pub ContextValue:Option<String>,

	/// The thread's label.
	pub Label:Option<String>,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
