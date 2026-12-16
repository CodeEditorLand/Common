//! # SourceControlManagement::DTO::Resource: one changed file
//!
//! A serializable struct representing a single item within a source control
//! group, such as a file that has been modified, added, or deleted.
//!
//! Exports: `Struct`.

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
