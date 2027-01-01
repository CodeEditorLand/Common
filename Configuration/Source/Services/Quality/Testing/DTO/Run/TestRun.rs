//! # Testing::DTO::Run::TestRun: One test run

/// One test run.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RunTestRun {
	/// The run's host-assigned identifier.
	#[serde(rename = "id", alias = "iD")]
	pub ID: u32,

	/// The controller that owns the run.
	#[serde(rename = "controllerId", alias = "controllerID")]
	pub ControllerID: String,

	/// The run's display name.
	pub Name: Option<String>,

	/// Whether this is a debug run.
	pub IsDebug: bool,

	/// Whether the run has completed.
	pub Completed: bool,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
