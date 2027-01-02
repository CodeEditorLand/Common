//! # Common::Test::Wire::Session::QuickPickItem_Extended_Fields_Round_Trip: `Kind` serializes under `type` (never `kind`) and accepts the legacy `kind` alias; the six extended fields serialize under `type`, `iconPath`, `buttons`
//!
//! ## Contract
//!
//! - `Kind` serializes under `type` (never `kind`) and accepts the legacy
//!   `kind` alias; the six extended fields serialize under `type`, `iconPath`,
//!   `buttons`, `tooltip`, `resourceUri` and `handle`, stay additive, and
//!   decode the ext-host shape; a default item serializes only `label`.

#[test]
fn Fn() {
	use Common::UserInterface::DTO::QuickPickItem::DTOQuickPickItem as QuickPickItem;
	use TestSupport::{RoundTrip, Wire};

	let Item = QuickPickItem {
		Label: "main.rs".to_string(),

		Description: Some("src".to_string()),

		Detail: Some("Modified".to_string()),

		Picked: Some(true),

		AlwaysShow: Some(true),

		Kind: Some("item".to_string()),

		IconPath: Some(serde_json::json!({ "id": "file-code" })),

		Buttons: Some(vec![serde_json::json!({
			"handle": 3,
			"iconPathDto": { "id": "gear" },
			"tooltip": "Configure"
		})]),

		Tooltip: Some(serde_json::json!("Open the file")),

		ResourceURI: Some(serde_json::json!({
			"path": "/w/main.rs",
			"scheme": "file"
		})),

		Handle: Some(7),
	};

	let JSON = RoundTrip::JSON::Fn(&Item);

	assert_eq!(Wire::Key::Fn(&JSON, "label"), serde_json::json!("main.rs"));

	assert_eq!(Wire::Key::Fn(&JSON, "description"), serde_json::json!("src"));

	assert_eq!(Wire::Key::Fn(&JSON, "detail"), serde_json::json!("Modified"));

	assert_eq!(Wire::Key::Fn(&JSON, "picked"), serde_json::json!(true));

	assert_eq!(Wire::Key::Fn(&JSON, "alwaysShow"), serde_json::json!(true));

	assert_eq!(Wire::Key::Fn(&JSON, "type"), serde_json::json!("item"));

	assert_eq!(
		Wire::Key::Fn(&JSON, "iconPath"),
		serde_json::json!({ "id": "file-code" })
	);

	assert_eq!(
		Wire::Key::Fn(&JSON, "buttons"),
		serde_json::json!([{
			"handle": 3,
			"iconPathDto": { "id": "gear" },
			"tooltip": "Configure"
		}])
	);

	assert_eq!(
		Wire::Key::Fn(&JSON, "tooltip"),
		serde_json::json!("Open the file")
	);

	assert_eq!(
		Wire::Key::Fn(&JSON, "resourceUri"),
		serde_json::json!({ "path": "/w/main.rs", "scheme": "file" })
	);

	assert_eq!(Wire::Key::Fn(&JSON, "handle"), serde_json::json!(7));

	assert_eq!(JSON.as_object().expect("object").len(), 11);

	Wire::Absent::Fn(&JSON, "kind");

	assert_eq!(
		RoundTrip::JSON::Fn(&QuickPickItem::default()),
		serde_json::json!({ "label": "" })
	);

	RoundTrip::Legacy::Fn(
		serde_json::json!({
			"alwaysShow": true,
			"buttons": [{
				"handle": 3,
				"iconPathDto": { "id": "gear" },
				"tooltip": "Configure"
			}],
			"description": "src",
			"detail": "Modified",
			"handle": 7,
			"iconPath": { "id": "file-code" },
			"kind": "item",
			"label": "main.rs",
			"picked": true,
			"resourceUri": { "path": "/w/main.rs", "scheme": "file" },
			"tooltip": "Open the file"
		}),
		&Item,
	);

	let Historic = QuickPickItem {
		Label: "Plain".to_string(),

		Description: Some("Desc".to_string()),

		Picked: Some(false),

		AlwaysShow: Some(false),

		..Default::default()
	};

	assert_eq!(
		RoundTrip::JSON::Fn(&Historic),
		serde_json::json!({
			"label": "Plain",
			"description": "Desc",
			"picked": false,
			"alwaysShow": false
		})
	);

	let Separator: QuickPickItem =
		serde_json::from_str(r#"{"label":"Recent","type":"separator"}"#)
			.expect("deserialise separator");

	assert_eq!(Separator.Kind.as_deref(), Some("separator"));

	assert_eq!(Separator.Handle, None);

	assert_eq!(Separator.Buttons, None);

	let Plain: QuickPickItem =
		serde_json::from_str(r#"{"label":"Plain"}"#).expect("deserialise");

	assert_eq!(Plain.Kind, None);
}
