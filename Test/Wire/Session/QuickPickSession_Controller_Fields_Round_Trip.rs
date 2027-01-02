//! # Common::Test::Wire::Session::QuickPickSession_Controller_Fields_Round_Trip: the live-controller fields serialize under `valueSelection` and `busy` alongside the historic camelCase fields; a default session omits both and keeps ten
//!
//! ## Contract
//!
//! - The live-controller fields serialize under `valueSelection` and `busy`
//!   alongside the historic camelCase fields; a default session omits both and
//!   keeps ten historic fields; `busy: false` and `(1, 1)` round-trip;
//!   malformed shapes are refused.

#[test]
fn Fn() {
	use Common::Window::DTO::Session::QuickPickSession::SessionQuickPickSession as Session;
	use TestSupport::{RoundTrip, Wire};

	let Full = Session {
		ID: 9,

		Items: vec![serde_json::json!({"label": "One"})],

		ActiveItems: vec!["one".to_string()],

		SelectedItems: vec!["two".to_string()],

		Value: "o".to_string(),

		Title: Some("Choose".to_string()),

		PlaceHolder: Some("Pick an item".to_string()),

		CanSelectMany: true,

		ValidationMessage: Some("Required".to_string()),

		Severity: Some(2),

		ValueSelection: Some((1, 3)),

		Busy: Some(true),
	};

	let JSON = RoundTrip::JSON::Fn(&Full);

	assert_eq!(Wire::Key::Fn(&JSON, "value"), serde_json::json!("o"));

	assert_eq!(Wire::Key::Fn(&JSON, "activeItems"), serde_json::json!(["one"]));

	assert_eq!(
		Wire::Key::Fn(&JSON, "selectedItems"),
		serde_json::json!(["two"])
	);

	assert_eq!(Wire::Key::Fn(&JSON, "canSelectMany"), serde_json::json!(true));

	assert_eq!(
		Wire::Key::Fn(&JSON, "placeHolder"),
		serde_json::json!("Pick an item")
	);

	assert_eq!(
		Wire::Key::Fn(&JSON, "validationMessage"),
		serde_json::json!("Required")
	);

	assert_eq!(
		Wire::Key::Fn(&JSON, "valueSelection"),
		serde_json::json!([1, 3])
	);

	assert_eq!(Wire::Key::Fn(&JSON, "busy"), serde_json::json!(true));

	assert_eq!(JSON.as_object().expect("object").len(), 12);

	let Default_JSON = RoundTrip::JSON::Fn(&Session::default());

	let Object = Default_JSON.as_object().expect("object");

	Wire::Absent::Fn(&Default_JSON, "valueSelection");

	Wire::Absent::Fn(&Default_JSON, "busy");

	assert_eq!(Object.len(), 10);

	let Edge = Session {
		ID: 2,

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
