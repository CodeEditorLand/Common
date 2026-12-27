//! # Common::Test::Wire::SourceControl::QuickDiffState_Uri_Fields_Use_CamelCase
//!
//! ## Contract
//!
//! - `QuickDiffState::Struct` serializes `modifiedUri` and `originalUri`, never
//!   emits `modifiedURI`/`originalURI`, and accepts the legacy spellings on
//!   deserialisation.

#[test]
fn Fn() {
	use Common::SourceControlManagement::DTO::QuickDiff::QuickDiffState::Struct as QuickDiffState;
	use TestSupport::{RoundTrip, Wire};

	let State = QuickDiffState {
		ModifiedURI:"file:///modified.ts".to_string(),

		OriginalURI:Some("file:///original.ts".to_string()),

		Changes:vec![serde_json::json!({ "modified": "x" })],
	};

	let Json = RoundTrip::Json::Fn(&State);

	assert_eq!(
		Wire::Key::Fn(&Json, "modifiedUri"),
		serde_json::json!("file:///modified.ts")
	);

	assert_eq!(
		Wire::Key::Fn(&Json, "originalUri"),
		serde_json::json!("file:///original.ts")
	);

	Wire::Absent::Fn(&Json, "modifiedURI");

	Wire::Absent::Fn(&Json, "originalURI");

	RoundTrip::Legacy::Fn(
		serde_json::json!({
			"changes": [{ "modified": "x" }],
			"modifiedURI": "file:///modified.ts",
			"originalURI": "file:///original.ts"
		}),
		&State,
	);
}
