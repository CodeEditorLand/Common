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
//! - `MarkerData`: the `IMarkerData`-compatible marker wire shape (`severity`,
//!   one-based start/end line and column, `message`, `source`, `code`,
//!   `modelVersionId`, `relatedInformation`, `tags`, `origin`), fields
//!   serialised `camelCase` with the optional fields omitted when `None` and an
//!   empty `Message` omitted.
//! - `MUST` keep `URIs` as string URIs so the event payload stays a flat
//!   serializable carrier (mechanism: `Vec<String>` field).
//!
//! ## Limits
//!
//! - Does not hold the diagnostics themselves: `Diagnostic::Manager` owns the
//!   entry map and the `GetAllDiagnostics` read.

use serde::{Deserialize, Serialize};
use serde_json::Value;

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

/// One diagnostic marker, compatible with VS Code's `IMarkerData`.
///
/// Mirrors the Mountain `ApplicationState::DTO::MarkerDataDTO` wire payload:
/// 1-based start/end positions plus optional source, code, model version,
/// related information, tags and reporting origin.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MarkerData {
	/// Severity level of the marker.
	pub Severity:u32,

	/// Human-readable diagnostic message.
	#[serde(skip_serializing_if = "String::is_empty")]
	pub Message:String,

	/// Start line number (1-based).
	pub StartLineNumber:u32,

	/// Start column number (1-based).
	pub StartColumn:u32,

	/// End line number (1-based).
	pub EndLineNumber:u32,

	/// End column number (1-based).
	pub EndColumn:u32,

	/// Diagnostic source (e.g. `typescript`, `rustc`).
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Source:Option<String>,

	/// Diagnostic code for quick-fix lookup (string or object).
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Code:Option<Value>,

	/// Document version the marker is associated with.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub ModelVersionID:Option<u64>,

	/// Related diagnostic information.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub RelatedInformation:Option<Value>,

	/// Additional marker tags.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Tags:Option<Vec<u32>>,

	/// Ext-host id that reported the marker, when one did.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Origin:Option<String>,
}
