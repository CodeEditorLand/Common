//! # Common::Test::Wire::SourceControl::Provider_RootURI_Alias_Round_Trips: `Provider::DTOProviderRow` serializes `rootUri` (never `rootURI`), `parentHandle`, `iconPath` and `inputBoxDocumentUri` (never `inputBoxDocumentURI`), omits
//!
//! ## Contract
//!
//! - `Provider::DTOProviderRow` serializes `rootUri` (never `rootURI`),
//!   `parentHandle`, `iconPath` and `inputBoxDocumentUri` (never
//!   `inputBoxDocumentURI`), omits every `None` option, defaults `identifier`
//!   to empty when omitted, and accepts the legacy
//!   `rootURI`/`inputBoxDocumentURI` spellings.

#[test]
fn Fn() {
	use Common::SourceControlManagement::DTO::Provider::DTOProviderRow as Provider;
	use TestSupport::{RoundTrip, Wire};

	let Root = serde_json::json!({ "path": "/workspace", "scheme": "file" });

	let Icon = serde_json::json!({ "color": "themeColor", "id": "git" });

	let Document =
		serde_json::json!({ "path": "/input", "scheme": "vscode-scm" });

	let Full = Provider {
		Handle: 7,

		Identifier: "git".to_string(),

		Label: "Git".to_string(),

		RootURI: Some(Root.clone()),

		ParentHandle: Some(3),

		IconPath: Some(Icon.clone()),

		InputBoxDocumentURI: Some(Document.clone()),

		Count: Some(3),

		CommitTemplate: None,

		AcceptInputCommand: None,

		InputBox: None,
	};

	let JSON = RoundTrip::JSON::Fn(&Full);

	assert_eq!(Wire::Key::Fn(&JSON, "rootUri"), Root);

	Wire::Absent::Fn(&JSON, "rootURI");

	assert_eq!(Wire::Key::Fn(&JSON, "parentHandle"), serde_json::json!(3));

	assert_eq!(Wire::Key::Fn(&JSON, "iconPath"), Icon);

	assert_eq!(Wire::Key::Fn(&JSON, "inputBoxDocumentUri"), Document);

	Wire::Absent::Fn(&JSON, "inputBoxDocumentURI");

	assert_eq!(Wire::Key::Fn(&JSON, "identifier"), serde_json::json!("git"));

	assert_eq!(Wire::Key::Fn(&JSON, "label"), serde_json::json!("Git"));

	assert_eq!(Wire::Key::Fn(&JSON, "count"), serde_json::json!(3));

	Wire::Absent::Fn(&JSON, "commitTemplate");

	Wire::Absent::Fn(&JSON, "acceptInputCommand");

	Wire::Absent::Fn(&JSON, "inputBox");

	RoundTrip::Legacy::Fn(
		serde_json::json!({
			"count": 3,
			"handle": 7,
			"iconPath": Icon,
			"identifier": "git",
			"inputBoxDocumentURI": Document,
			"label": "Git",
			"parentHandle": 3,
			"rootURI": Root
		}),
		&Full,
	);

	let Defaulted: Provider = serde_json::from_value(serde_json::json!({
		"handle": 1,
		"label": "Git",
		"rootUri": null
	}))
	.expect("identifier defaults to empty");

	assert_eq!(Defaulted.Identifier, "");

	assert_eq!(Defaulted.RootURI, None);

	assert_eq!(Defaulted.ParentHandle, None);

	assert_eq!(Defaulted.IconPath, None);

	assert_eq!(Defaulted.InputBoxDocumentURI, None);
}
