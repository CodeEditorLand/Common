//! # Tasks::DTO::Execution::TaskProcess: The process backing one task execution

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The process backing one task execution.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The process's display name.
	pub Name:String,

	/// The process identifier, when running.
	pub ProcessID:Option<u32>,

	/// The process exit code, when finished.
	pub ExitCode:Option<i32>,
}
