//! # Workspace::DTO::TextDiff::TextDiffResponse: The complete result of `workspace.getTextDiff`

/// The complete result of `workspace.getTextDiff`.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// The line-level changes between the two documents.
	pub Changes:Vec<super::TextDiffChange::Struct>,

	/// Completion information for the computation.
	pub Complete:super::TextDiffComplete::Struct,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
