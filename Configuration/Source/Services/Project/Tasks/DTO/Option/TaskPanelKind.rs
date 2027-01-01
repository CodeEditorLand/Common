//! # Tasks::DTO::Option::TaskPanelKind: Which terminal panel a task uses

/// Which terminal panel a task uses.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum OptionTaskPanelKind {

	/// Reuse the shared panel.
	Shared = 1,

	/// Use a dedicated panel.
	Dedicated = 2,

	/// Always create a new panel.
	New = 3,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
