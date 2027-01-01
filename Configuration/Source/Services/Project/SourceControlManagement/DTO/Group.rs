//! # SourceControlManagement::DTO::Group: a resource group
//!
//! ## Contract
//!
//! - `DTOGroup`: a serializable named group of resources under one provider
//!   (for example "Changes" or "Staged Changes"), with `ProviderHandle`,
//!   `Identifier` and `Label`.
//! - `MUST` serialize the fields `camelCase` (mechanism: `#[serde(rename_all =
//!   "camelCase")]`).
//!
//! ## Limits
//!
//! - Does not validate the handle, identifier or label, and does not hold the
//!   group's resources: the source control provider owns group construction.

/// A named group of resources under one provider.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DTOGroup {
	/// The handle of the provider that owns this group.
	pub ProviderHandle: u32,

	/// The group's unique identifier within its provider.
	pub Identifier: String,

	/// The human-readable label shown in the SCM view.
	pub Label: String,
	// Add other properties like `HideWhenEmpty`, etc.
}

use serde::{Deserialize, Serialize};
