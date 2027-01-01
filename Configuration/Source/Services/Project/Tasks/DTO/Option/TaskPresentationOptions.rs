//! # Tasks::DTO::Option::TaskPresentationOptions: Task terminal presentation options

/// Execution::Task::ExecutionTaskRow terminal presentation options.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OptionTaskPresentationOptions {
	/// Whether the terminal is revealed.
	pub Reveal: Option<super::TaskRevealKind::OptionTaskRevealKind>,

	/// Whether the terminal panel is focused.
	pub Focus: Option<bool>,

	/// Whether the task runs in a shared panel.
	pub Panel: Option<super::TaskPanelKind::OptionTaskPanelKind>,

	/// Whether the terminal is cleared before running.
	pub Clear: Option<bool>,

	/// Whether the terminal is closed after running.
	pub Close: Option<bool>,

	/// Whether command echoing is shown.
	pub Echo: Option<bool>,

	/// Whether the task's output is shown in the terminal.
	pub ShowReuseMessage: Option<bool>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
