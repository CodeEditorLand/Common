//! # Common::Test::Wire::Session::InputBoxSession_Controller_Fields_Round_Trip: the live-controller fields serialize under `valueSelection` (a two-number array) and `busy`; a default session omits both and keeps eight historic fields
//!
//! ## Contract
//!
//! - The live-controller fields serialize under `valueSelection` (a two-number
//!   array) and `busy`; a default session omits both and keeps eight historic
//!   fields; `busy: false` and `(1, 1)` round-trip; malformed shapes are
//!   refused.

#[test]
fn Fn() {
	use Common::Window::DTO::Session::InputBoxSession::SessionInputBoxSession as Session;
	use TestSupport::{RoundTrip, Wire};

	let Full = Session {
		ID: 7,

		Value: "hello".to_string(),

		Title: Some("Name".to_string()),

		PlaceHolder: Some("Type a name".to_string()),

		Prompt: Some("Pick a name".to_string()),

		Password: true,

		ValidationMessage: Some("Required".to_string()),

		Severity: Some(3),

		ValueSelection: Some((2, 5)),

		Busy: Some(true),
	};

	let JSON = RoundTrip::JSON::Fn(&Full);

	assert_eq!(Wire::Key::Fn(&JSON, "value"), serde_json::json!("hello"));

	assert_eq!(Wire::Key::Fn(&JSON, "password"), serde_json::json!(true));

	assert_eq!(
		Wire::Key::Fn(&JSON, "validationMessage"),
		serde_json::json!("Required")
	);

	assert_eq!(
		Wire::Key::Fn(&JSON, "valueSelection"),
		serde_json::json!([2, 5])
	);

	assert_eq!(Wire::Key::Fn(&JSON, "busy"), serde_json::json!(true));

	assert_eq!(JSON.as_object().expect("object").len(), 10);

	let Default_JSON = RoundTrip::JSON::Fn(&Session::default());

	let Object = Default_JSON.as_object().expect("object");

	Wire::Absent::Fn(&Default_JSON, "valueSelection");

	Wire::Absent::Fn(&Default_JSON, "busy");

	assert_eq!(Object.len(), 8);

	let Edge = Session {
		ID: 1,

		Value: "abc".to_string(),

		ValueSelection: Some((1, 1)),

		Busy: Some(false),

		..Default::default()
	};

	let JSON = RoundTrip::JSON::Fn(&Edge);

	assert_eq!(
		Wire::Key::Fn(&JSON, "valueSelection"),
		serde_json::json!([1, 1])
	);

	assert_eq!(Wire::Key::Fn(&JSON, "busy"), serde_json::json!(false));

	let Absent: Session =
		serde_json::from_value(serde_json::to_value(&Edge).expect("serialise"))
			.expect("deserialise");

	assert_eq!(Absent.ValueSelection, Some((1, 1)));

	assert_eq!(Absent.Busy, Some(false));

	let Base = serde_json::to_value(&Session::default()).expect("base");

	for (Key, Bad) in [
		("valueSelection", serde_json::json!("2,5")),
		("valueSelection", serde_json::json!([2])),
		("valueSelection", serde_json::json!([2, 5, 7])),
		("valueSelection", serde_json::json!([-1, 5])),
		("valueSelection", serde_json::json!([2, 5.5])),
		("busy", serde_json::json!("yes")),
		("busy", serde_json::json!(1)),
	] {
		let mut JSON = Base.clone();

		JSON.as_object_mut().expect("object").insert(Key.to_string(), Bad);

		assert!(
			serde_json::from_value::<Session>(JSON).is_err(),
			"expected refusal for {Key}"
		);
	}
}
