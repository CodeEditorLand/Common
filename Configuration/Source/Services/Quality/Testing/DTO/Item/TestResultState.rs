//! # Testing::DTO::Item::TestResultState: The state of one test result

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The state of one test result.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Enum {
	/// The test is queued.
	Queued = 0,

	/// The test is running.
	Running = 1,

	/// The test passed.
	Passed = 2,

	/// The test failed.
	Failed = 3,

	/// The test was skipped.
	Skipped = 4,

	/// The test errored.
	Errored = 5,
}
