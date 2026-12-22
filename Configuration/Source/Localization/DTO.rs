//! # Localization::DTO: localization bundle data transfer objects
//!
//! ## Contract
//!
//! - `Bundle`: a serializable bundle carrier holding the bundle's message
//!   contents and its source URI, fields serialised `camelCase`.
//! - `Locale`: one selectable UI locale (`ID`, `Label`).
//! - `MUST` keep `Contents` as a JSON object keyed by message key (mechanism:
//!   `Value` field).
//! - `MUST` keep `URI` optional because a built-in bundle has no file URI
//!   (mechanism: `Option<String>` field).
//!
//! ## Limits
//!
//! - Does not validate message placeholders or plural forms: the host owns
//!   message formatting.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One localization bundle.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Bundle {
	/// The bundle's message map, keyed by message key.
	pub Contents:Value,

	/// The bundle file's URI, when the bundle has one.
	pub URI:Option<String>,
}

/// One selectable UI locale.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Locale {
	/// The locale identifier (for example `en`, `de`).
	pub ID:String,

	/// The locale's display label.
	pub Label:String,
}
