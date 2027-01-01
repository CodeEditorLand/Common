//! # Workspace::DTO::TextDiff::TextDiffMove: One detected text move between two documents

/// One detected text move between two documents.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TextDiffTextDiffMove {
	/// The line range in the original document that was moved.
	pub OriginalRange: Value,

	/// The line range in the modified document where the text moved to.
	pub ModifiedRange: Value,

	/// The changes within the moved text.
	pub Changes: Vec<super::TextDiffChange::TextDiffTextDiffChange>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;
