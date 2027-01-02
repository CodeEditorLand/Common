//! # Common::Test::Wire::Notification::Message_Historic_Shape_And_Hints_Round_Trip: default options serialize to `{}`; an options value with only `title` and `detail` serializes exactly those keys; the ext-host `useCustom` / `notificationId`
//!
//! ## Contract
//!
//! - Default options serialize to `{}`; an options value with only `title` and
//!   `detail` serializes exactly those keys; the ext-host `useCustom` /
//!   `notificationId` hints deserialize, round-trip and stay `None` when
//!   absent.

#[test]
fn Fn() {
	use Common::UserInterface::DTO::Message::DTOMessageRow as Message;
	use TestSupport::{RoundTrip, Wire};

	assert_eq!(
		RoundTrip::Text::Fn(&Message::default()),
		"{}",
		"every None option is omitted"
	);

	let Historic = Message {
		Title: Some("Title".to_string()),

		Detail: Some("Detail".to_string()),

		..Default::default()
	};

	assert_eq!(
		RoundTrip::JSON::Fn(&Historic),
		serde_json::json!({ "title": "Title", "detail": "Detail" })
	);

	let Decoded: Message = serde_json::from_str(
		r#"{"detail":"Done","useCustom":false,"notificationId":"ext-7"}"#,
	)
	.expect("deserialise hints");

	assert_eq!(Decoded.Detail.as_deref(), Some("Done"));

	assert_eq!(Decoded.UseCustom, Some(false));

	assert_eq!(Decoded.NotificationID.as_deref(), Some("ext-7"));

	let JSON = RoundTrip::JSON::Fn(&Decoded);

	assert_eq!(Wire::Key::Fn(&JSON, "useCustom"), serde_json::json!(false));

	assert_eq!(
		Wire::Key::Fn(&JSON, "notificationId"),
		serde_json::json!("ext-7")
	);

	RoundTrip::Legacy::Fn(
		serde_json::json!({
			"detail": "Done",
			"notificationID": "ext-7",
			"useCustom": false
		}),
		&Decoded,
	);

	let Absent: Message =
		serde_json::from_str(r#"{"detail":"Done"}"#).expect("historic");

	assert_eq!(Absent.UseCustom, None);

	assert_eq!(Absent.NotificationID, None);
}
