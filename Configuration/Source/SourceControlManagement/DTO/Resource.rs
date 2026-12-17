//! # SourceControlManagement::DTO::Resource: one changed file
//!
//! ## What this is
//!
//! One item within a source control group: provider handle, group identifier,
//! resource URI (`resourceUri`) and decorations (colour, tooltip, status icon).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the source
//!   control provider owns resource construction.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One resource under source control.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	pub ProviderHandle:u32,

	pub GroupIdentifier:String,

	/// The URI of the resource. Serialized `URIComponents`.
	#[serde(rename = "resourceUri")]
	pub ResourceURI:Value,

	/// A DTO for decorations like color, tooltip, and file status icons.
	/// Serialized `SourceControlResourceDecorations`.
	pub Decorations:Value,
}
