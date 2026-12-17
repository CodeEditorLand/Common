//! # LocationDTO
//!
//! ## What this is
//!
//! A serializable location, analogous to `vscode.Location`: a URL plus a
//! range, used by go-to-definition and find-references results.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the provider owns
//!   location construction.

use serde::{Deserialize, Serialize};
use url::Url;

use super::Range;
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
