//! # Storage::DTO::StorageChangeEvent: The keys changed in one storage scope

/// The keys changed in one storage scope.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DTOStorageChangeEvent {
	/// Whether the change applies to global storage.
	pub IsGlobalScope: bool,

	/// The keys whose values changed.
	pub Keys: Vec<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
