//! # Diagnostic::DTO::DiagnosticCollection: One diagnostic collection

/// One diagnostic collection.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DTODiagnosticCollection {
	/// The host-assigned collection handle.
	pub Handle: u32,

	/// The collection's name.
	pub Name: String,

	/// How many resource entries the collection currently holds.
	pub EntryCount: u32,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
