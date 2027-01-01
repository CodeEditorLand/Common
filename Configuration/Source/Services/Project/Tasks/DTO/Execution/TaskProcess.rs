//! # Tasks::DTO::Execution::TaskProcess: The process backing one task execution

/// The process backing one task execution.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ExecutionTaskProcess {
	/// The process's display name.
	pub Name: String,

	/// The process identifier, when running.
	#[serde(rename = "processId", alias = "processID")]
	pub ProcessID: Option<u32>,

	/// The process exit code, when finished.
	pub ExitCode: Option<i32>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
