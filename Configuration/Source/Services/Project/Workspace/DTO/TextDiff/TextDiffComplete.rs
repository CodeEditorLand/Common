//! # Workspace::DTO::TextDiff::TextDiffComplete: Completion information for one text-diff computation

/// Completion information for one text-diff computation.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TextDiffTextDiffComplete {
	/// Whether both documents are byte-wise identical.
	pub Identical: bool,

	/// Whether the computation timed out and the result may be inaccurate.
	pub MayBeIncomplete: bool,

	/// The detected text moves; empty unless moves were requested.
	pub Moves: Vec<super::TextDiffMove::TextDiffTextDiffMove>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;
