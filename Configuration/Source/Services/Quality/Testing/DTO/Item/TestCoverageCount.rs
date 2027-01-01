//! # Testing::DTO::Item::TestCoverageCount: TestCoverageCount

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ItemTestCoverageCount {

	/// The covered count.
	pub Covered:u32,

	/// The total count.
	pub Total:u32,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
