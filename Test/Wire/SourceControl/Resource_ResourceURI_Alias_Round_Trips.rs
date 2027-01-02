//! # Common::Test::Wire::SourceControl::Resource_ResourceURI_Alias_Round_Trips: `Resource::DTOResource` serializes `resourceUri` (never `resourceURI`) and accepts the legacy `resourceURI` spelling
//!
//! ## Contract
//!
//! - `Resource::DTOResource` serializes `resourceUri` (never `resourceURI`) and
//!   accepts the legacy `resourceURI` spelling.

#[test]
fn Fn() {
	use Common::SourceControlManagement::DTO::Resource::DTOResource as Resource;
	use TestSupport::{RoundTrip, Wire};

	let URI = serde_json::json!({ "path": "/w/a.rs", "scheme": "file" });

	let Changed = Resource {
		ProviderHandle: 7,

		GroupIdentifier: "changes".to_string(),

		ResourceURI: URI.clone(),

		Decorations: serde_json::json!({ "strikeThrough": true }),
	};

	let JSON = RoundTrip::JSON::Fn(&Changed);

	assert_eq!(Wire::Key::Fn(&JSON, "resourceUri"), URI);

	Wire::Absent::Fn(&JSON, "resourceURI");

	assert_eq!(
		Wire::Key::Fn(&JSON, "groupIdentifier"),
		serde_json::json!("changes")
	);

	assert_eq!(
		Wire::Key::Fn(&JSON, "decorations"),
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
