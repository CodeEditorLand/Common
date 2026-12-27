//! # Common::Test::Wire::SourceControl::GroupUpdate_GroupId_Alias_Round_Trips
//!
//! ## Contract
//!
//! - `GroupUpdate::Struct` serializes `groupId` (never `groupID`), omits
//!   `providerHandle` when `None`, and accepts the legacy `groupID` spelling.

#[test]
fn Fn() {
	use Common::SourceControlManagement::DTO::GroupUpdate::Struct as GroupUpdate;
	use TestSupport::{RoundTrip, Wire};

	let Update = GroupUpdate {
		ProviderHandle:Some(7),

		GroupID:"changes".to_string(),

		Label:"Changes".to_string(),
	};

	let Json = RoundTrip::Json::Fn(&Update);

	assert_eq!(Wire::Key::Fn(&Json, "groupId"), serde_json::json!("changes"));

	assert_eq!(Wire::Key::Fn(&Json, "label"), serde_json::json!("Changes"));

	assert_eq!(Wire::Key::Fn(&Json, "providerHandle"), serde_json::json!(7));

	Wire::Absent::Fn(&Json, "groupID");

	RoundTrip::Legacy::Fn(
		serde_json::json!({
			"groupID": "changes",
			"label": "Changes",
			"providerHandle": 7
		}),
		&Update,
	);

	let No_Handle = GroupUpdate {
		ProviderHandle:None,

		GroupID:"staged".to_string(),

		Label:"Staged".to_string(),
	};

	Wire::Absent::Fn(&RoundTrip::Json::Fn(&No_Handle), "providerHandle");
}
