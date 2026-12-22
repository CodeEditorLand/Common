//! # Progress::DTO: progress data transfer objects
//!
//! ## Contract
//!
//! - `ProgressLocation`: fixed discriminant enum mirroring VS Code's
//!   `ProgressLocation`.
//! - `ProgressOptions`: serializable progress options, fields serialised
//!   `camelCase`.
//! - `MUST NOT` renumber `ProgressLocation`: Cocoon reads the discriminant as
//!   a wire contract (mechanism: `#[repr(u8)]` and fixed assignments).
//! - Refuses an unknown discriminant on deserialization (mechanism: serde
//!   enum deserialization).
//!
//! ## Limits
//!
//! - Does not validate the progress title or `cancellable` flag: the host
//!   owns presentation and cancellation.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Where progress is shown.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ProgressLocation {
	/// The source control view.
	SourceControl = 1,

	/// The window status area.
	Window = 10,

	/// A notification.
	Notification = 15,
}

/// Options for a progress operation.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProgressOptions {
	/// The progress location.
	pub Location:Option<ProgressLocation>,

	/// The progress title.
	pub Title:Option<String>,

	/// Whether the operation can be cancelled.
	pub Cancellable:Option<bool>,

	/// Extra location-specific options.
	pub LocationOptions:Option<Value>,
}
