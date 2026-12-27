//! # Common::Test::Wire::SourceControl::Provider_RootUri_Alias_Round_Trips
//!
//! ## Contract
//!
//! - `Provider::Struct` serializes `rootUri` (never `rootURI`), `parentHandle`,
//!   `iconPath` and `inputBoxDocumentUri` (never `inputBoxDocumentURI`), omits
//!   every `None` option, defaults `identifier` to empty when omitted, and
//!   accepts the legacy `rootURI`/`inputBoxDocumentURI` spellings.

#[test]
fn Fn() {
	use Common::SourceControlManagement::DTO::Provider::Struct as Provider;
	use TestSupport::{RoundTrip, Wire};

	let Root = serde_json::json!({ "path": "/workspace", "scheme": "file" });

	let Icon = serde_json::json!({ "id": "git", "color": "themeColor" });

	let Document =
		serde_json::json!({ "path": "/input", "scheme": "vscode-scm" });

	let Full = Provider {
		Handle:7,

		Identifier:"git".to_string(),

		Label:"Git".to_string(),

		RootURI:Some(Root.clone()),

		ParentHandle:Some(3),

		IconPath:Some(Icon.clone()),

		InputBoxDocumentURI:Some(Document.clone()),

		Count:Some(3),

		CommitTemplate:None,

		AcceptInputCommand:None,

		InputBox:None,
	};

	let Json = RoundTrip::Json::Fn(&Full);

	assert_eq!(Wire::Key::Fn(&Json, "rootUri"), Root);

	Wire::Absent::Fn(&Json, "rootURI");

	assert_eq!(Wire::Key::Fn(&Json, "parentHandle"), serde_json::json!(3));

	assert_eq!(Wire::Key::Fn(&Json, "iconPath"), Icon);

	assert_eq!(Wire::Key::Fn(&Json, "inputBoxDocumentUri"), Document);

	Wire::Absent::Fn(&Json, "inputBoxDocumentURI");

	assert_eq!(Wire::Key::Fn(&Json, "identifier"), serde_json::json!("git"));

	assert_eq!(Wire::Key::Fn(&Json, "label"), serde_json::json!("Git"));

	assert_eq!(Wire::Key::Fn(&Json, "count"), serde_json::json!(3));

	Wire::Absent::Fn(&Json, "commitTemplate");

	Wire::Absent::Fn(&Json, "acceptInputCommand");

	Wire::Absent::Fn(&Json, "inputBox");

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

	let Defaulted:Provider = serde_json::from_value(serde_json::json!({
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
