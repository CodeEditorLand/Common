//! # Tasks::DTO::Execution::TaskExecution: One running task execution

/// One running task execution.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// The execution identifier the host assigned.
	pub ID:String,

	/// The task being executed.
	pub Task:super::Task::Struct,

	/// The execution's process ID, when running.
	pub ProcessID:Option<u32>,

	/// The execution's exit code, when finished.
	pub ExitCode:Option<i32>,

	/// Whether the execution has finished.
	pub IsCompleted:bool,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
