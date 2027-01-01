//! # Tasks::DTO::Option::TaskRunOn: Where a task runs

/// Where a task runs.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum OptionTaskRunOn {

	/// Use the default run location.
	Default = 0,

	/// Run in the folder.
	Folder = 1,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
