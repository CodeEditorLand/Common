//! # Progress::DTO::ProgressLocation: Where progress is shown

/// Where progress is shown.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum DTOProgressLocation {

	/// The source control view.
	SourceControl = 1,

	/// The window status area.
	Window = 10,

	/// A notification.
	Notification = 15,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
