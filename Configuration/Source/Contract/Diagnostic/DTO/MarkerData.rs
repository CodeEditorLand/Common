//! # Diagnostic::DTO::MarkerData: One diagnostic marker, compatible with VS Code's `IMarkerData`

/// One diagnostic marker, compatible with VS Code's `IMarkerData`.
///
/// Mirrors the Mountain `ApplicationState::DTO::MarkerDataDTO` wire payload:
/// 1-based start/end positions plus optional source, code, model version,
/// related information, tags and reporting origin.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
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
	#[serde(
		rename = "modelVersionId",
		alias = "modelVersionID",
		skip_serializing_if = "Option::is_none"
	)]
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

use serde::{Deserialize, Serialize};
use serde_json::Value;
