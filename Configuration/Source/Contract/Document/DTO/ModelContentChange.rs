//! # Document::DTO::ModelContentChange: One text change: the range to replace and the new text to insert

/// One text change: the range to replace and the new text to insert.
///
/// `Text` may be empty for a deletion and `Range` may be empty for an
/// insertion.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DTOModelContentChange {
	/// The range of text to replace.
	pub Range: RangeDTO,

	/// The new text to insert (may be empty for a deletion).
	pub Text: String,
}

use serde::{Deserialize, Serialize};

use crate::LanguageFeature::DTO::Range::DTORange as RangeDTO;
