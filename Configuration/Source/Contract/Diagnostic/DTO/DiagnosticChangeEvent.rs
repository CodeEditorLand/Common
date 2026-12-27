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

/// Wire-shape tests for the diagnostic-change event DTO.
#[cfg(test)]
mod Test {
	use super::Struct;

	/// The plural acronym field `URIs` serialises as `uris` (not `uRIs` or
	/// `urIs`) and accepts the legacy `uRIs` spelling on deserialisation.
	#[test]
	fn UrisFieldUsesCamelCaseWireName() {
		let Event = Struct {
			URIs:vec!["file:///a.ts".to_string(), "file:///b.ts".to_string()],
		};

		let Json = serde_json::to_value(&Event).expect("serialise");

		assert_eq!(
			Json,
			serde_json::json!({ "uris": ["file:///a.ts", "file:///b.ts"] })
		);

		assert!(Json.get("uRIs").is_none());

		assert!(Json.get("urIs").is_none());

		let Legacy:Struct = serde_json::from_value(serde_json::json!({
			"uRIs": ["file:///a.ts", "file:///b.ts"]
		}))
		.expect("legacy spelling");

		assert_eq!(Legacy, Event);
	}
}
