//! # SourceControlManagement::DTO::Group: a resource group
//!
//! A serializable struct representing a group of source control resources
//! (e.g., "Changes", "Staged Changes").
//!
//! Exports: `Struct`.

use serde::{Deserialize, Serialize};

/// A named group of resources under one provider.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	pub ProviderHandle:u32,

	pub Identifier:String,

	pub Label:String,
	// Add other properties like `HideWhenEmpty`, etc.
}
