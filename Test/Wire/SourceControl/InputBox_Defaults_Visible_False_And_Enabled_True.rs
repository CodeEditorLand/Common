//! # Common::Test::Wire::SourceControl::InputBox_Defaults_Visible_False_And_Enabled_True: `InputBox::Struct` omits `placeholder` when `None`, defaults `visible` to `false` and `enabled` to `true` when the wire omits them, and serializes
//!
//! ## Contract
//!
//! - `InputBox::Struct` omits `placeholder` when `None`, defaults `visible` to
//!   `false` and `enabled` to `true` when the wire omits them, and serializes
//!   `value`/`visible`/`enabled`.

#[test]
fn Fn() {
	use Common::SourceControlManagement::DTO::InputBox::DTOInputBoxRow as InputBox;
	use TestSupport::{RoundTrip, Wire};

	let Defaulted: InputBox = serde_json::from_value(serde_json::json!({
		"value": "draft"
	}))
	.expect("defaults applied");

	assert_eq!(Defaulted.Value, "draft");

	assert_eq!(Defaulted.Placeholder, None);

	assert!(!Defaulted.Visible);

	assert!(Defaulted.Enabled);

	let Box = InputBox {
		Value: "draft".to_string(),

		Placeholder: Some("Message".to_string()),

		Visible: true,

		Enabled: true,
	};

	let JSON = RoundTrip::JSON::Fn(&Box);

	assert_eq!(Wire::Key::Fn(&JSON, "value"), serde_json::json!("draft"));

	assert_eq!(
		Wire::Key::Fn(&JSON, "placeholder"),
		serde_json::json!("Message")
	);

	assert_eq!(Wire::Key::Fn(&JSON, "visible"), serde_json::json!(true));

	assert_eq!(Wire::Key::Fn(&JSON, "enabled"), serde_json::json!(true));

	Wire::Absent::Fn(
		&RoundTrip::JSON::Fn(&InputBox {
			Value: "".to_string(),

			Placeholder: None,

			Visible: false,

			Enabled: true,
		}),
		"placeholder",
	);
}
