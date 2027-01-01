//! # Workspace::DTO::TextDiff::TextDiffOptions: Options for `workspace.getTextDiff`

/// Options for `workspace.getTextDiff`.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TextDiffTextDiffOptions {

	/// Whether leading and trailing whitespace changes are ignored.
	pub IgnoreTrimWhitespace:Option<bool>,

	/// Maximum computation time in milliseconds; `0` means no limit.
	pub MaxComputationTimeMs:Option<u32>,

	/// Whether moved text blocks are computed.
	pub ComputeMoves:Option<bool>,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
