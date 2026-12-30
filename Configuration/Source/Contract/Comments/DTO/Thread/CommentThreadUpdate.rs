//! # Comments::DTO::Thread::CommentThreadUpdate: The fields an update may change on a comment thread

/// The fields an update may change on a comment thread.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// The replacement range.
	pub Range:Option<Value>,

	/// The replacement comments.
	pub Comments:Option<Vec<super::super::Content::Comment::Struct>>,

	/// The replacement collapsible state.
	pub CollapsibleState:Option<super::CommentThreadCollapsibleState::Enum>,

	/// The replacement resolved state.
	pub State:Option<super::CommentThreadState::Enum>,

	/// The replacement applicability.
	pub Applicability:Option<super::CommentThreadApplicability::Enum>,

	/// The replacement context value.
	pub ContextValue:Option<String>,

	/// The replacement label.
	pub Label:Option<String>,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
