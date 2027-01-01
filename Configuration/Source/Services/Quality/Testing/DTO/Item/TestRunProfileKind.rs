//! # Testing::DTO::Item::TestRunProfileKind: The kind of a test-run profile

/// The kind of a test-run profile.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ItemTestRunProfileKind {

	/// A run profile.
	Run = 1,

	/// A debug profile.
	Debug = 2,

	/// A coverage profile.
	Coverage = 3,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
