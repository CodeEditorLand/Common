//! # Tasks::DTO: task data transfer objects
//!
//! ## Contract
//!
//! - `TaskScope`, `TaskRevealKind`, `TaskPanelKind` and `TaskRunOn`: fixed
//!   discriminant enums mirroring VS Code's `TaskScope`, `TaskRevealKind`,
//!   `TaskPanelKind` and `TaskRunOn`.
//! - `Task`, `TaskExecution` and `TaskPresentationOptions`: serializable shapes
//!   for the `tasks` namespace, fields serialised `camelCase`.
//! - `TaskProcess`: the process descriptor carried by task-process events.
//! - `MUST NOT` renumber the enums: Cocoon reads the discriminants as a wire
//!   contract (mechanism: `#[repr(u8)]` and fixed assignments).
//! - Refuses an unknown discriminant on deserialization (mechanism: serde enum
//!   deserialization).
//!
//! ## Limits
//!
//! - Does not validate `Definition` or `Execution`: they stay opaque `Value`s
//!   because each task type has its own definition shape.
//! - Does not model task events; they cross the Sky event channel.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The scope a task applies to.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TaskScope {
	/// The task is available globally.
	Global = 1,

	/// The task is available in the current workspace.
	Workspace = 2,

	/// The task is available in a specific folder.
	Folder = 3,
}

/// How a task's terminal is revealed.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TaskRevealKind {
	/// Always reveal the terminal.
	Always = 1,

	/// Reveal only when the task is silent.
	Silent = 2,

	/// Never reveal the terminal.
	Never = 3,
}

/// Which terminal panel a task uses.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TaskPanelKind {
	/// Reuse the shared panel.
	Shared = 1,

	/// Use a dedicated panel.
	Dedicated = 2,

	/// Always create a new panel.
	New = 3,
}

/// Where a task runs.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TaskRunOn {
	/// Use the default run location.
	Default = 0,

	/// Run in the folder.
	Folder = 1,
}

/// Task terminal presentation options.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TaskPresentationOptions {
	/// Whether the terminal is revealed.
	pub Reveal:Option<TaskRevealKind>,

	/// Whether the terminal panel is focused.
	pub Focus:Option<bool>,

	/// Whether the task runs in a shared panel.
	pub Panel:Option<TaskPanelKind>,

	/// Whether the terminal is cleared before running.
	pub Clear:Option<bool>,

	/// Whether the terminal is closed after running.
	pub Close:Option<bool>,

	/// Whether command echoing is shown.
	pub Echo:Option<bool>,

	/// Whether the task's output is shown in the terminal.
	pub ShowReuseMessage:Option<bool>,
}

/// One task contributed by a provider.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Task {
	/// The task's definition, opaque because its shape depends on the task
	/// type.
	pub Definition:Value,

	/// The task's scope.
	pub Scope:Option<TaskScope>,

	/// The task's display name.
	pub Name:String,

	/// The task's type identifier.
	pub Type:Option<String>,

	/// The task's source (for example the contributing extension).
	pub Source:Option<String>,

	/// The task's execution specification, opaque to Common.
	pub Execution:Option<Value>,

	/// The task's presentation options.
	pub Presentation:Option<TaskPresentationOptions>,

	/// The task's problem matchers.
	pub ProblemMatchers:Vec<String>,

	/// The task's detail text.
	pub Detail:Option<String>,

	/// Whether the task is a background task.
	pub IsBackground:bool,
}

/// One running task execution.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TaskExecution {
	/// The execution identifier the host assigned.
	pub ID:String,

	/// The task being executed.
	pub Task:Task,

	/// The execution's process ID, when running.
	pub ProcessID:Option<u32>,

	/// The execution's exit code, when finished.
	pub ExitCode:Option<i32>,

	/// Whether the execution has finished.
	pub IsCompleted:bool,
}

/// The process backing one task execution.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TaskProcess {
	/// The process's display name.
	pub Name:String,

	/// The process identifier, when running.
	pub ProcessID:Option<u32>,

	/// The process exit code, when finished.
	pub ExitCode:Option<i32>,
}
