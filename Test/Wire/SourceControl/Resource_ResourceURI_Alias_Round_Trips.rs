//! # Common::Test::Wire::SourceControl::Resource_ResourceUri_Alias_Round_Trips
//!
//! ## Contract
//!
//! - `Resource::Struct` serializes `resourceUri` (never `resourceURI`) and
//!   accepts the legacy `resourceURI` spelling.

#[test]
fn Fn() {
	use Common::SourceControlManagement::DTO::Resource::Struct as Resource;
	use TestSupport::{RoundTrip, Wire};

	let URI = serde_json::json!({ "path": "/w/a.rs", "scheme": "file" });

	let Changed = Resource {
		ProviderHandle:7,

		GroupIdentifier:"changes".to_string(),

		ResourceURI:URI.clone(),

		Decorations:serde_json::json!({ "strikeThrough": true }),
	};

	let Json = RoundTrip::Json::Fn(&Changed);

	assert_eq!(Wire::Key::Fn(&Json, "resourceUri"), URI);

	Wire::Absent::Fn(&Json, "resourceURI");

	assert_eq!(
		Wire::Key::Fn(&Json, "groupIdentifier"),
		serde_json::json!("changes")
	);

	assert_eq!(
		Wire::Key::Fn(&Json, "decorations"),
		serde_json::json!({ "strikeThrough": true })
	);

	RoundTrip::Legacy::Fn(
		serde_json::json!({
			"decorations": { "strikeThrough": true },
			"groupIdentifier": "changes",
			"providerHandle": 7,
			"resourceURI": URI
		}),
		&Changed,
	);
}
