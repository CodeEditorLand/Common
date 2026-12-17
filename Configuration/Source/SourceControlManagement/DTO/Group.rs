//! # SourceControlManagement::DTO::Group: a resource group
//!
//! ## What this is
//!
//! A serializable named group of source control resources under one provider
//! (for example "Changes" or "Staged Changes"), carrying the provider handle,
//! identifier and label.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the source
//!   control provider owns group construction and validation.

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
