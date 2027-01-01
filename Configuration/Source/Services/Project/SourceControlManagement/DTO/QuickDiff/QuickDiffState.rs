//! # SourceControlManagement::DTO::QuickDiff::QuickDiffState: One quick-diff result

/// One quick-diff result.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct QuickDiffQuickDiffState {
	/// The URI of the modified resource.
	#[serde(rename = "modifiedUri", alias = "modifiedURI")]
	pub ModifiedURI: String,

	/// The URI of the original resource, when one exists.
	#[serde(rename = "originalUri", alias = "originalURI")]
	pub OriginalURI: Option<String>,

	/// The opaque changes between the original and the modified resource.
	pub Changes: Vec<Value>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
