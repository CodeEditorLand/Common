//! # Common::Test::Wire::Notification::Message_Malformed_Hints_Are_Refused: non-boolean `useCustom` and non-string `notificationId` are refused rather than coerced
//!
//! ## Contract
//!
//! - Non-boolean `useCustom` and non-string `notificationId` are refused rather
//!   than coerced.

#[test]
fn Fn() {
	use Common::UserInterface::DTO::Message::DTOMessageRow as Message;

	for Bad in [
		r#"{"useCustom":"yes"}"#,
		r#"{"useCustom":1}"#,
		r#"{"notificationId":7}"#,
		r#"{"notificationId":true}"#,
	] {
		assert!(
			serde_json::from_str::<Message>(Bad).is_err(),
			"expected refusal for {Bad}"
		);
	}
}
