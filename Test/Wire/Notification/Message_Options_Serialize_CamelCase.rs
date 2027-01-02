//! # Common::Test::Wire::Notification::Message_Options_Serialize_CamelCase: every message option serializes under its camelCase wire name; the ext-host hints use `useCustom` and `notificationId`, and the legacy `notificationID` key is
//!
//! ## Contract
//!
//! - Every message option serializes under its camelCase wire name; the
//!   ext-host hints use `useCustom` and `notificationId`, and the legacy
//!   `notificationID` key is never emitted.

#[test]
fn Fn() {
	use Common::UserInterface::DTO::Message::DTOMessageRow as Message;
	use TestSupport::{RoundTrip, Wire};

	let Options = Message {
		Title: Some("Heads up".to_string()),

		IsModal: Some(true),

		Detail: Some("Something happened".to_string()),

		ItemList: Some(vec!["Retry".to_string(), "Dismiss".to_string()]),

		UseCustom: Some(true),

		NotificationID: Some("notif-42".to_string()),
	};

	let JSON = RoundTrip::JSON::Fn(&Options);

	assert_eq!(Wire::Key::Fn(&JSON, "title"), serde_json::json!("Heads up"));

	assert_eq!(Wire::Key::Fn(&JSON, "isModal"), serde_json::json!(true));

	assert_eq!(
		Wire::Key::Fn(&JSON, "detail"),
		serde_json::json!("Something happened")
	);

	assert_eq!(
		Wire::Key::Fn(&JSON, "itemList"),
		serde_json::json!(["Retry", "Dismiss"])
	);

	assert_eq!(Wire::Key::Fn(&JSON, "useCustom"), serde_json::json!(true));

	assert_eq!(
		Wire::Key::Fn(&JSON, "notificationId"),
		serde_json::json!("notif-42")
	);

	assert_eq!(JSON.as_object().expect("object").len(), 6);

	Wire::Absent::Fn(&JSON, "notificationID");
}
