//! # Common::Test::Wire::Notification::Message_Options_Serialize_CamelCase
//!
//! ## Contract
//!
//! - Every message option serializes under its camelCase wire name; the
//!   ext-host hints use `useCustom` and `notificationId`, and the legacy
//!   `notificationID` key is never emitted.

#[test]
fn Fn() {
	use Common::UserInterface::DTO::Message::Struct as Message;
	use TestSupport::{RoundTrip, Wire};

	let Options = Message {
		Title:Some("Heads up".to_string()),

		IsModal:Some(true),

		Detail:Some("Something happened".to_string()),

		ItemList:Some(vec!["Retry".to_string(), "Dismiss".to_string()]),

		UseCustom:Some(true),

		NotificationID:Some("notif-42".to_string()),
	};

	let Json = RoundTrip::Json::Fn(&Options);

	assert_eq!(Wire::Key::Fn(&Json, "title"), serde_json::json!("Heads up"));

	assert_eq!(Wire::Key::Fn(&Json, "isModal"), serde_json::json!(true));

	assert_eq!(
		Wire::Key::Fn(&Json, "detail"),
		serde_json::json!("Something happened")
	);

	assert_eq!(
		Wire::Key::Fn(&Json, "itemList"),
		serde_json::json!(["Retry", "Dismiss"])
	);

	assert_eq!(Wire::Key::Fn(&Json, "useCustom"), serde_json::json!(true));

	assert_eq!(
		Wire::Key::Fn(&Json, "notificationId"),
		serde_json::json!("notif-42")
	);

	assert_eq!(Json.as_object().expect("object").len(), 6);

	Wire::Absent::Fn(&Json, "notificationID");
}
