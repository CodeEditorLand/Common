//! # Tasks::DTO::Execution::Task: One task contributed by a provider

/// One task contributed by a provider.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ExecutionTaskRow {

	/// The task's definition, opaque because its shape depends on the task
	/// type.
	pub Definition:Value,

	/// The task's scope.
	pub Scope:Option<super::super::Option::TaskScope::OptionTaskScope>,

	/// The task's display name.
	pub Name:String,

	/// The task's type identifier.
	pub Type:Option<String>,

	/// The task's source (for example the contributing extension).
	pub Source:Option<String>,

	/// The task's execution specification, opaque to Common.
	pub Execution:Option<Value>,

	/// The task's presentation options.
	pub Presentation:
		Option<super::super::Option::TaskPresentationOptions::OptionTaskPresentationOptions>,

	/// The task's problem matchers.
	pub ProblemMatchers:Vec<String>,

	/// The task's detail text.
	pub Detail:Option<String>,

	/// Whether the task is a background task.
	pub IsBackground:bool,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
