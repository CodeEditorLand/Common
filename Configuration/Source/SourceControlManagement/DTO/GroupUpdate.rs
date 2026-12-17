//! # SourceControlManagement::DTO::GroupUpdate: change a group
//!
//! ## What this is
//!
//! The serializable update for a source control group's label (and optional
//! provider handle) without touching its resource list.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the source
//!   control provider owns update validation.

use serde::{Deserialize, Serialize};

/// The new properties of one group.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The handle of the provider that owns the group. Optional: callers that
	/// pass the handle as a positional argument may omit this field.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub ProviderHandle:Option<u32>,

	/// The unique identifier for the group within its provider.
	#[serde(rename = "groupId")]
	pub GroupID:String,

	/// The new human-readable label for the group.
	pub Label:String,
	// Other properties like `HideWhenEmpty` could be added here.
}
