//! # Tasks::DTO::Option::TaskScope: The scope a task applies to

/// The scope a task applies to.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum OptionTaskScope {

	/// The task is available globally.
	Global = 1,

	/// The task is available in the current workspace.
	Workspace = 2,

	/// The task is available in a specific folder.
	Folder = 3,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
