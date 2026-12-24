//! # Testing::DTO::Item::TestCoverageCount: TestCoverageCount

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The covered count.
	pub Covered:u32,

	/// The total count.
	pub Total:u32,
}
