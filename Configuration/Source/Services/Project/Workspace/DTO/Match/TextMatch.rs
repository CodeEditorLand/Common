//! # Workspace::DTO::Match::TextMatch: One matching line with its preview, column ranges and context lines

/// One matching line with its preview, column ranges and context lines.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MatchTextMatch {
	/// Matching line text, trimmed of its newline and capped at 512 bytes.
	pub Preview: String,

	/// One-based line number.
	pub LineNumber: u64,

	/// Per-line ranges where the matcher actually matched.
	pub Columns: Vec<super::ColumnRange::MatchColumnRange>,

	/// Capture groups of the regex matches on this line.
	#[serde(default, skip_serializing_if = "Vec::is_empty")]
	pub Captures: Vec<super::CaptureGroup::MatchCaptureGroup>,

	/// Context lines before the match.
	#[serde(default, skip_serializing_if = "Vec::is_empty")]
	pub ContextBefore: Vec<String>,

	/// Context lines after the match.
	#[serde(default, skip_serializing_if = "Vec::is_empty")]
	pub ContextAfter: Vec<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;
