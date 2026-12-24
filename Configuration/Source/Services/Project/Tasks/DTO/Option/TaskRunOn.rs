//! # Tasks::DTO::Option::TaskRunOn: Where a task runs

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Where a task runs.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Enum {
	/// Use the default run location.
	Default = 0,

	/// Run in the folder.
	Folder = 1,
}
