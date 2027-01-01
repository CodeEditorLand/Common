//! # Storage::DTO::StorageEntry: One stored key/value pair

/// One stored key/value pair.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DTOStorageEntry {
	/// The entry's key.
	pub Key: String,

	/// The entry's value.
	pub Value: Value,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
