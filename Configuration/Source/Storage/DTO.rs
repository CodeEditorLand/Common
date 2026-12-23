//! # Storage::DTO: storage-change data transfer objects
//!
//! ## Contract
//!
//! - `StorageChangeEvent`: the scope flag and keys changed by one storage
//!   change, fields serialised `camelCase`.
//! - `StorageEntry`: one key/value pair as returned by an enumeration, fields
//!   serialised `camelCase`.
//!
//! ## Limits
//!
//! - Does not hold the whole store: `Storage::Provider` owns reads and writes.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The keys changed in one storage scope.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StorageChangeEvent {
	/// Whether the change applies to global storage.
	pub IsGlobalScope:bool,

	/// The keys whose values changed.
	pub Keys:Vec<String>,
}

/// One stored key/value pair.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StorageEntry {
	/// The entry's key.
	pub Key:String,

	/// The entry's value.
	pub Value:Value,
}
