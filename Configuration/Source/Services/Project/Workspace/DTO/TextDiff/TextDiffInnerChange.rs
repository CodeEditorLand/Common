//! # Workspace::DTO::TextDiff::TextDiffInnerChange: One character-level change within a `TextDiffChange`

/// One character-level change within a
/// `TextDiffChange::TextDiffTextDiffChange`.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TextDiffTextDiffInnerChange {
	/// The range in the original document.
	pub OriginalRange: Value,

	/// The range in the modified document.
	pub ModifiedRange: Value,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;
