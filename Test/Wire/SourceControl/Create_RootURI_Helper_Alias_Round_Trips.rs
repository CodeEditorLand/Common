//! # Common::Test::Wire::SourceControl::Create_RootURI_Helper_Alias_Round_Trips: `Create::DTOCreate` serializes `id` and `rootUri` through `URLSerializationHelper`, serializes `parentHandle`, `iconPath` and `inputBoxDocumentUri` (never
//!
//! ## Contract
//!
//! - `Create::DTOCreate` serializes `id` and `rootUri` through
//!   `URLSerializationHelper`, serializes `parentHandle`, `iconPath` and
//!   `inputBoxDocumentUri` (never `inputBoxDocumentURI`), omits absent options,
//!   and accepts the legacy `iD`/`rootURI`/`inputBoxDocumentURI` spellings.

#[test]
fn Fn() {
	use Common::SourceControlManagement::DTO::Create::DTOCreate as Create;
	use TestSupport::{RoundTrip, Wire};
	use url::Url;

	let Icon = serde_json::json!({ "color": "themeColor", "id": "git" });

	let Document =
		serde_json::json!({ "path": "/input", "scheme": "vscode-scm" });

	let Made = Create {
		ID: "git".to_string(),

		Label: "Git".to_string(),

		RootURI: Url::parse("file:///workspace").expect("url"),

		Handle: Some(5),

		ParentHandle: Some(2),

		IconPath: Some(Icon.clone()),

		InputBoxDocumentURI: Some(Document.clone()),
	};

	let JSON = RoundTrip::JSON::Fn(&Made);

	assert_eq!(Wire::Key::Fn(&JSON, "id"), serde_json::json!("git"));

	assert_eq!(
		Wire::Key::Fn(&JSON, "rootUri"),
		serde_json::json!("file:///workspace")
	);

	assert_eq!(Wire::Key::Fn(&JSON, "handle"), serde_json::json!(5));

	assert_eq!(Wire::Key::Fn(&JSON, "parentHandle"), serde_json::json!(2));

	assert_eq!(Wire::Key::Fn(&JSON, "iconPath"), Icon);

	assert_eq!(Wire::Key::Fn(&JSON, "inputBoxDocumentUri"), Document);

	Wire::Absent::Fn(&JSON, "inputBoxDocumentURI");

	Wire::Absent::Fn(&JSON, "iD");

	Wire::Absent::Fn(&JSON, "rootURI");

	RoundTrip::Legacy::Fn(
		serde_json::json!({
			"handle": 5,
			"iD": "git",
			"iconPath": Icon,
			"inputBoxDocumentURI": Document,
			"label": "Git",
			"parentHandle": 2,
			"rootURI": "file:///workspace"
		}),
		&Made,
	);

	let No_Handle = Create {
		ID: "hg".to_string(),

		Label: "Mercurial".to_string(),

		RootURI: Url::parse("file:///repo").expect("url"),

		Handle: None,

		ParentHandle: None,

		IconPath: None,

		InputBoxDocumentURI: None,
	};

	let Sparse = RoundTrip::JSON::Fn(&No_Handle);

	Wire::Absent::Fn(&Sparse, "handle");

	Wire::Absent::Fn(&Sparse, "parentHandle");

	Wire::Absent::Fn(&Sparse, "iconPath");

	Wire::Absent::Fn(&Sparse, "inputBoxDocumentUri");
}
