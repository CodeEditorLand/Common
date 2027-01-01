//! # SourceControlManagement::DTO::Resource: one changed file
//!
//! ## Contract
//!
//! - `DTOResource`: one resource within a source control group, carrying
//!   `ProviderHandle`, `GroupIdentifier`, `ResourceURI` and `Decorations`.
//! - `MUST` serialize the fields `camelCase` and spell the URI key
//!   `resourceUri` (mechanism: `#[serde(rename_all = "camelCase")]` and
//!   `#[serde(rename = "resourceUri")]`).
//!
//! ## Limits
//!
//! - Does not validate the handle, group identifier, URI or decorations: the
//!   source control provider owns resource construction.
//! - `ResourceURI` and `Decorations` are opaque JSON values (the
//!   `URIComponents` and `SourceControlResourceDecorations` shapes); this file
//!   does not model their fields.

/// One resource under source control.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DTOResource {
	/// The handle of the provider that owns this resource.
	pub ProviderHandle: u32,

	/// The identifier of the group this resource belongs to.
	pub GroupIdentifier: String,

	/// The URI of the resource. Serialized `URIComponents`.
	#[serde(rename = "resourceUri", alias = "resourceURI")]
	pub ResourceURI: Value,

	/// A DTO for decorations like color, tooltip, and file status icons.
	/// Serialized `SourceControlResourceDecorations`.
	pub Decorations: Value,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
