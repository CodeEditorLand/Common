//! # Common::Test::Wire::Acronym::Plural_Acronym_Fields_Use_CamelCase
//!
//! ## Contract
//!
//! - `DiagnosticChangeEvent::URIs` serializes as `uris` (not `uRIs` or `urIs`)
//!   and accepts the legacy `uRIs` spelling on deserialisation.

#[test]
fn Fn() {
	use Common::Diagnostic::DTO::DiagnosticChangeEvent::Struct as Event;
	use TestSupport::{RoundTrip, Wire};

	let Change = Event {
		URIs:vec!["file:///a.ts".to_string(), "file:///b.ts".to_string()],
	};

	let Json = RoundTrip::Json::Fn(&Change);

	assert_eq!(
		Json,
		serde_json::json!({ "uris": ["file:///a.ts", "file:///b.ts"] })
	);

	Wire::Absent::Fn(&Json, "uRIs");

	Wire::Absent::Fn(&Json, "urIs");

	RoundTrip::Legacy::Fn(
		serde_json::json!({
			"uRIs": ["file:///a.ts", "file:///b.ts"]
		}),
		&Change,
	);
}
