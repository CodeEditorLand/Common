//! # SourceControlManagement::DTO::GroupUpdate: change a group
//!
//! ## Contract
//!
//! - `DTOGroupUpdate`: the serializable update of one group's `Label`, its
//!   `GroupID` and an optional `ProviderHandle`.
//! - `MUST` serialize `GroupID` as `groupId` and omit `ProviderHandle` when it
//!   is `None` (mechanism: `#[serde(rename = "groupId")]` and
//!   `#[serde(skip_serializing_if = "Option::is_none")]`).
//!
//! ## Limits
//!
//! - Does not carry or touch the group's resource list: only the label, group
//!   id and optional handle cross the wire.
//! - Does not validate the update: the source control provider owns it.

/// The new properties of one group.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DTOGroupUpdate {
	/// The handle of the provider that owns the group. Optional: callers that
	/// pass the handle as a positional argument may omit this field.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub ProviderHandle: Option<u32>,

	/// The unique identifier for the group within its provider.
	#[serde(rename = "groupId", alias = "groupID")]
	pub GroupID: String,

	/// The new human-readable label for the group.
	pub Label: String,
	// Other properties like `HideWhenEmpty` could be added here.
}

use serde::{Deserialize, Serialize};
