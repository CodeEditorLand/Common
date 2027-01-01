//! # Testing::DTO::Item::TestRunRequest: One test-run request

/// One test-run request.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ItemTestRunRequest {
	/// The specific items to run, or `None` for all items.
	pub Include: Option<Vec<String>>,

	/// The items to exclude.
	pub Exclude: Vec<String>,

	/// Whether this is a debug run.
	pub IsDebug: bool,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
