//! # Common::Test::Wire::Acronym::ID_Fields_Use_CamelCase_And_Accept_Legacy: `DebugThread::ID`, `BrowserTab::{ID, URL}`, `InputBoxSession::ID` and `QuickPickSession::ID` serialize under the JS camelCase spelling (`id`, `url`), never
//!
//! ## Contract
//!
//! - `DebugThread::ID`, `BrowserTab::{ID, URL}`, `InputBoxSession::ID` and
//!   `QuickPickSession::ID` serialize under the JS camelCase spelling (`id`,
//!   `url`), never emit `iD`/`uRL`, and accept the legacy spelling on
//!   deserialisation.

#[test]
fn Fn() {
	use Common::{
		Debug::DTO::Inspect::DebugThread::InspectDebugThread as DebugThread,
		Window::DTO::Session::{
			BrowserTab::SessionBrowserTab as BrowserTab,
			InputBoxSession::SessionInputBoxSession as InputBoxSession,
			QuickPickSession::SessionQuickPickSession as QuickPickSession,
		},
	};
	use TestSupport::{RoundTrip, Wire};

	let Thread = DebugThread { ID: 7, Name: "main".to_string() };

	let JSON = RoundTrip::JSON::Fn(&Thread);

	assert_eq!(JSON, serde_json::json!({ "id": 7, "name": "main" }));

	Wire::Absent::Fn(&JSON, "iD");

	RoundTrip::Legacy::Fn(
		serde_json::json!({ "iD": 7, "name": "main" }),
		&Thread,
	);

	let Tab = BrowserTab {
		ID: "tab-1".to_string(),

		URL: "https://example.test/".to_string(),

		Title: "Example".to_string(),

		ViewColumn: Some(1),

		Active: true,

		State: None,
	};

	let JSON = RoundTrip::JSON::Fn(&Tab);

	assert_eq!(Wire::Key::Fn(&JSON, "id"), serde_json::json!("tab-1"));

	assert_eq!(
		Wire::Key::Fn(&JSON, "url"),
		serde_json::json!("https://example.test/")
	);

	Wire::Absent::Fn(&JSON, "iD");

	Wire::Absent::Fn(&JSON, "uRL");

	RoundTrip::Legacy::Fn(
		serde_json::json!({
			"active": true,
			"iD": "tab-1",
			"state": null,
			"title": "Example",
			"uRL": "https://example.test/",
			"viewColumn": 1
		}),
		&Tab,
	);

	let Box = InputBoxSession {
		ID: 7,

		Value: "hello".to_string(),

		..Default::default()
	};

	let JSON = RoundTrip::JSON::Fn(&Box);

	assert_eq!(Wire::Key::Fn(&JSON, "id"), serde_json::json!(7));

	Wire::Absent::Fn(&JSON, "iD");

	RoundTrip::Legacy::Fn(
		serde_json::json!({
			"iD": 7,
			"password": false,
			"value": "hello"
		}),
		&Box,
	);

	let Pick = QuickPickSession {
		ID: 9,

		Value: "o".to_string(),
		..Default::default()
	};

	let JSON = RoundTrip::JSON::Fn(&Pick);

	assert_eq!(Wire::Key::Fn(&JSON, "id"), serde_json::json!(9));

	Wire::Absent::Fn(&JSON, "iD");

	RoundTrip::Legacy::Fn(
		serde_json::json!({
			"activeItems": [],
			"canSelectMany": false,
			"iD": 9,
			"items": [],
			"selectedItems": [],
			"value": "o"
		}),
		&Pick,
	);
}
