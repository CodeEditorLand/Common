//! # Progress::DTO::ProgressOptions: Options for a progress operation

/// Options for a progress operation.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DTOProgressOptions {
	/// The progress location.
	pub Location: Option<super::ProgressLocation::DTOProgressLocation>,

	/// The progress title.
	pub Title: Option<String>,

	/// Whether the operation can be cancelled.
	pub Cancellable: Option<bool>,

	/// Extra location-specific options.
	pub LocationOptions: Option<Value>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
