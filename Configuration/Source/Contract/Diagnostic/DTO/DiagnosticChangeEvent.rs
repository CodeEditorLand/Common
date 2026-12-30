//! # Diagnostic::DTO::DiagnosticChangeEvent: The URIs whose diagnostics changed

/// The URIs whose diagnostics changed.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// The URIs whose diagnostics changed.
	#[serde(rename = "uris", alias = "uRIs")]
	pub URIs:Vec<String>,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
