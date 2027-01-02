//! # Common::Test::Wire::SourceControl::QuickDiffState_URI_Fields_Use_CamelCase: `QuickDiffState::QuickDiffQuickDiffState` serializes `modifiedUri` and `originalUri`, never emits `modifiedURI`/`originalURI`, and accepts the legacy spellings
//!
//! ## Contract
//!
//! - `QuickDiffState::QuickDiffQuickDiffState` serializes `modifiedUri` and
//!   `originalUri`, never emits `modifiedURI`/`originalURI`, and accepts the
//!   legacy spellings on deserialisation.

#[test]
fn Fn() {
	use Common::SourceControlManagement::DTO::QuickDiff::QuickDiffState::QuickDiffQuickDiffState as QuickDiffState;
	use TestSupport::{RoundTrip, Wire};

	let State = QuickDiffState {
		ModifiedURI: "file:///modified.ts".to_string(),

		OriginalURI: Some("file:///original.ts".to_string()),

		Changes: vec![serde_json::json!({ "modified": "x" })],
	};

	let JSON = RoundTrip::JSON::Fn(&State);

	assert_eq!(
		Wire::Key::Fn(&JSON, "modifiedUri"),
		serde_json::json!("file:///modified.ts")
	);

	assert_eq!(
		Wire::Key::Fn(&JSON, "originalUri"),
		serde_json::json!("file:///original.ts")
	);

	Wire::Absent::Fn(&JSON, "modifiedURI");

	Wire::Absent::Fn(&JSON, "originalURI");

	RoundTrip::Legacy::Fn(
		serde_json::json!({
			"changes": [{ "modified": "x" }],
			"modifiedURI": "file:///modified.ts",
			"originalURI": "file:///original.ts"
		}),
		&State,
	);
}
