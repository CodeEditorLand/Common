//! # Diagnostic::DTO: diagnostic-collection data transfer objects
//!
//! ## Contract
//!
//! - `DiagnosticChangeEvent`: the URIs whose diagnostics changed in one
//!   `languages.onDidChangeDiagnostics` notification, fields serialised
//!   `camelCase`.
//! - `DiagnosticCollection`: the observable state of one
//!   `languages.createDiagnosticCollection` collection (`Handle`, `Name` and
//!   `EntryCount`), fields serialised `camelCase`.
//! - `MUST` keep `URIs` as string URIs so the event payload stays a flat
//!   serializable carrier (mechanism: `Vec<String>` field).
//!
//! ## Limits
//!
//! - Does not hold the diagnostics themselves: `Diagnostic::Manager` owns the
//!   entry map and the `GetAllDiagnostics` read.

use serde::{Deserialize, Serialize};

/// The URIs whose diagnostics changed.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticChangeEvent {
	/// The URIs whose diagnostics changed.
	pub URIs:Vec<String>,
}

/// One diagnostic collection.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticCollection {
	/// The host-assigned collection handle.
	pub Handle:u32,

	/// The collection's name.
	pub Name:String,

	/// How many resource entries the collection currently holds.
	pub EntryCount:u32,
}
