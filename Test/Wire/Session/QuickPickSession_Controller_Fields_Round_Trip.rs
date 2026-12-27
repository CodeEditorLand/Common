//! # Common::Test::Wire::Session::QuickPickSession_Controller_Fields_Round_Trip
//!
//! ## Contract
//!
//! - The live-controller fields serialize under `valueSelection` and `busy`
//!   alongside the historic camelCase fields; a default session omits both and
//!   keeps ten historic fields; `busy: false` and `(1, 1)` round-trip;
//!   malformed shapes are refused.

#[test]
fn Fn() {
	use Common::Window::DTO::Session::QuickPickSession::Struct as Session;
	use TestSupport::{RoundTrip, Wire};

	let Full = Session {
		ID:9,

		Items:vec![serde_json::json!({"label": "One"})],

		ActiveItems:vec!["one".to_string()],

		SelectedItems:vec!["two".to_string()],

		Value:"o".to_string(),

		Title:Some("Choose".to_string()),

		PlaceHolder:Some("Pick an item".to_string()),

		CanSelectMany:true,

		ValidationMessage:Some("Required".to_string()),

		Severity:Some(2),

		ValueSelection:Some((1, 3)),

		Busy:Some(true),
	};

	let Json = RoundTrip::Json::Fn(&Full);

	assert_eq!(Wire::Key::Fn(&Json, "value"), serde_json::json!("o"));

	assert_eq!(Wire::Key::Fn(&Json, "activeItems"), serde_json::json!(["one"]));

	assert_eq!(
		Wire::Key::Fn(&Json, "selectedItems"),
		serde_json::json!(["two"])
	);

	assert_eq!(Wire::Key::Fn(&Json, "canSelectMany"), serde_json::json!(true));

	assert_eq!(
		Wire::Key::Fn(&Json, "placeHolder"),
		serde_json::json!("Pick an item")
	);

	assert_eq!(
		Wire::Key::Fn(&Json, "validationMessage"),
		serde_json::json!("Required")
	);

	assert_eq!(
		Wire::Key::Fn(&Json, "valueSelection"),
		serde_json::json!([1, 3])
	);

	assert_eq!(Wire::Key::Fn(&Json, "busy"), serde_json::json!(true));

	assert_eq!(Json.as_object().expect("object").len(), 12);

	let Default_Json = RoundTrip::Json::Fn(&Session::default());

	let Object = Default_Json.as_object().expect("object");

	Wire::Absent::Fn(&Default_Json, "valueSelection");

	Wire::Absent::Fn(&Default_Json, "busy");

	assert_eq!(Object.len(), 10);

	let Edge = Session {
		ID:2,

		Value:"abc".to_string(),

		ValueSelection:Some((1, 1)),

		Busy:Some(false),

		..Default::default()
	};

	let Json = RoundTrip::Json::Fn(&Edge);

	assert_eq!(
		Wire::Key::Fn(&Json, "valueSelection"),
		serde_json::json!([1, 1])
	);

	assert_eq!(Wire::Key::Fn(&Json, "busy"), serde_json::json!(false));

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
		let mut Json = Base.clone();

		Json.as_object_mut().expect("object").insert(Key.to_string(), Bad);

		assert!(
			serde_json::from_value::<Session>(Json).is_err(),
			"expected refusal for {Key}"
		);
	}
}
