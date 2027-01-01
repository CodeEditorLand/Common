//! # Configuration::DTO::Update: one configuration change
//!
//! ## Contract
//!
//! - `Struct { Key, Value, Scope }`: a serializable configuration change
//!   carrying the setting key, its new JSON value and the provider scope it
//!   applies to.
//! - `MUST` serialize field names verbatim as `key`, `value` and `scope`
//!   (mechanism: `#[serde(rename_all = "camelCase")]`).
//!
//! ## Limits
//!
//! - Does not validate that `Value` matches the setting's expected type.
//! - Holds no behaviour: it is a plain data struct.

/// Configuration update: a key, a value, and the scope the change applies to.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DTOUpdateRow {
	/// Configuration setting key.
	pub Key: String,

	/// New value for the setting.
	pub Value: Value,

	/// Scope the change applies to.
	pub Scope: ProviderScope::DTOProviderScope,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Configuration::DTO::ProviderScope;
