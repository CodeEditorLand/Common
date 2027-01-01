//! # LanguageFeature::DTO::Location: a URI plus a range
//!
//! ## Contract
//!
//! - `DTOLocation`: serializable location analogous to `vscode.Location`, with
//!   camelCase wire keys; `URI` is serialized through `URLSerializationHelper`.
//!
//! ## Limits
//!
//! - Nothing at this level: serializable data struct; the provider owns
//!   location construction.

/// A serializable struct representing a location, analogous to
/// `vscode.Location`. It is a core building block for features like "Go to
/// Definition" and "Find All References".
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DTOLocation {

	/// The URI of the resource.
	#[serde(rename = "uri", alias = "uRI", with = "URLSerializationHelper")]
	pub URI:Url,

	/// The range within the resource.
	pub Range:Range::DTORange,
}

use serde::{Deserialize, Serialize};

use url::Url;

use super::Range;

use crate::Utility::URLSerializationHelper;
