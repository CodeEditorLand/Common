//! # Common::Test::Wire::SourceControl::GroupUpdate_GroupID_Alias_Round_Trips: `GroupUpdate::DTOGroupUpdate` serializes `groupId` (never `groupID`), omits `providerHandle` when `None`, and accepts the legacy `groupID` spelling
//!
//! ## Contract
//!
//! - `GroupUpdate::DTOGroupUpdate` serializes `groupId` (never `groupID`),
//!   omits `providerHandle` when `None`, and accepts the legacy `groupID`
//!   spelling.

#[test]
fn Fn() {
	use Common::SourceControlManagement::DTO::GroupUpdate::DTOGroupUpdate as GroupUpdate;
	use TestSupport::{RoundTrip, Wire};

	let Update = GroupUpdate {
		ProviderHandle: Some(7),

		GroupID: "changes".to_string(),

		Label: "Changes".to_string(),
	};

	let JSON = RoundTrip::JSON::Fn(&Update);

	assert_eq!(Wire::Key::Fn(&JSON, "groupId"), serde_json::json!("changes"));

	assert_eq!(Wire::Key::Fn(&JSON, "label"), serde_json::json!("Changes"));

	assert_eq!(Wire::Key::Fn(&JSON, "providerHandle"), serde_json::json!(7));

	Wire::Absent::Fn(&JSON, "groupID");

	RoundTrip::Legacy::Fn(
		serde_json::json!({
			"groupID": "changes",
			"label": "Changes",
			"providerHandle": 7
		}),
		&Update,
	);

	Wire::Absent::Fn(
		&RoundTrip::JSON::Fn(&GroupUpdate {
			ProviderHandle: None,

			GroupID: "staged".to_string(),

			Label: "Staged".to_string(),
		}),
		"providerHandle",
	);
}
