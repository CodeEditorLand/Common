//! # Common::Test::Wire::Acronym::Plural_Acronym_Fields_Use_CamelCase: `DiagnosticChangeEvent::URIs` serializes as `uris` (not `uRIs` or `urIs`) and accepts the legacy `uRIs` spelling on deserialisation
//!
//! ## Contract
//!
//! - `DiagnosticChangeEvent::URIs` serializes as `uris` (not `uRIs` or `urIs`)
//!   and accepts the legacy `uRIs` spelling on deserialisation.

#[test]
fn Fn() {
	use Common::Diagnostic::DTO::DiagnosticChangeEvent::DTODiagnosticChangeEvent as Event;
	use TestSupport::{RoundTrip, Wire};

	let Change = Event {
		URIs: vec!["file:///a.ts".to_string(), "file:///b.ts".to_string()],
	};

	let JSON = RoundTrip::JSON::Fn(&Change);

	assert_eq!(
		JSON,
		serde_json::json!({ "uris": ["file:///a.ts", "file:///b.ts"] })
	);

	Wire::Absent::Fn(&JSON, "uRIs");

	Wire::Absent::Fn(&JSON, "urIs");

	RoundTrip::Legacy::Fn(
		serde_json::json!({
			"uRIs": ["file:///a.ts", "file:///b.ts"]
		}),
		&Change,
	);
}
