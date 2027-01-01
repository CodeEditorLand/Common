//! # Workspace::DTO::TextDiff::TextDiffChange: One line-level change between two documents

/// One line-level change between two documents.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TextDiffTextDiffChange {
	/// The line range in the original document.
	pub OriginalRange: Value,

	/// The line range in the modified document.
	pub ModifiedRange: Value,

	/// The character-level changes within this line range change.
	pub InnerChanges:
		Option<Vec<super::TextDiffInnerChange::TextDiffTextDiffInnerChange>>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;
