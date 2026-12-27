//! # Common::Test::Wire::SourceControl::Create_RootUri_Helper_Alias_Round_Trips
//!
//! ## Contract
//!
//! - `Create::Struct` serializes `id` and `rootUri` through
//!   `URLSerializationHelper`, serializes `parentHandle`, `iconPath` and
//!   `inputBoxDocumentUri` (never `inputBoxDocumentURI`), omits absent options,
//!   and accepts the legacy `iD`/`rootURI`/`inputBoxDocumentURI` spellings.

#[test]
fn Fn() {
	use Common::SourceControlManagement::DTO::Create::Struct as Create;
	use TestSupport::{RoundTrip, Wire};
	use url::Url;

	let Icon = serde_json::json!({ "id": "git", "color": "themeColor" });

	let Document =
		serde_json::json!({ "path": "/input", "scheme": "vscode-scm" });

	let Made = Create {
		ID:"git".to_string(),

		Label:"Git".to_string(),

		RootURI:Url::parse("file:///workspace").expect("url"),

		Handle:Some(5),

		ParentHandle:Some(2),

		IconPath:Some(Icon.clone()),

		InputBoxDocumentURI:Some(Document.clone()),
	};

	let Json = RoundTrip::Json::Fn(&Made);

	assert_eq!(Wire::Key::Fn(&Json, "id"), serde_json::json!("git"));

	assert_eq!(
		Wire::Key::Fn(&Json, "rootUri"),
		serde_json::json!("file:///workspace")
	);

	assert_eq!(Wire::Key::Fn(&Json, "handle"), serde_json::json!(5));

	assert_eq!(Wire::Key::Fn(&Json, "parentHandle"), serde_json::json!(2));

	assert_eq!(Wire::Key::Fn(&Json, "iconPath"), Icon);

	assert_eq!(Wire::Key::Fn(&Json, "inputBoxDocumentUri"), Document);

	Wire::Absent::Fn(&Json, "inputBoxDocumentURI");

	Wire::Absent::Fn(&Json, "iD");

	Wire::Absent::Fn(&Json, "rootURI");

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
		ID:"hg".to_string(),

		Label:"Mercurial".to_string(),

		RootURI:Url::parse("file:///repo").expect("url"),

		Handle:None,

		ParentHandle:None,

		IconPath:None,

		InputBoxDocumentURI:None,
	};

	let Sparse = RoundTrip::Json::Fn(&No_Handle);

	Wire::Absent::Fn(&Sparse, "handle");

	Wire::Absent::Fn(&Sparse, "parentHandle");

	Wire::Absent::Fn(&Sparse, "iconPath");

	Wire::Absent::Fn(&Sparse, "inputBoxDocumentUri");
}
