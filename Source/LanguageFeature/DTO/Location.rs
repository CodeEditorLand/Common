//! # LocationDTO
//!
//! Defines the Data Transfer Object for representing a location, which includes
//! a URI and a range within that resource.
//!
//! Exports: `Struct`.

use serde::{Deserialize, Serialize};
use url::Url;

use super::Range::Struct::Range::Struct;
use crate::Utility::Serialization::URLSerializationHelper;

/// A serializable struct representing a location, analogous to
/// `vscode.Location`. It is a core building block for features like "Go to
/// Definition" and "Find All References".
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The URI of the resource.
	#[serde(with = "URLSerializationHelper")]
	pub URI:Url,

	/// The range within the resource.
	pub Range:Range::Struct,
}
