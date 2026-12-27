//! # Common::Test::Wire::Acronym::Uri_Fields_Use_CamelCase_And_Accept_Legacy
//!
//! ## Contract
//!
//! - `ChatResource::URI`, `FileRenamePair::{OldURI, NewURI}`,
//!   `WorkspaceFolder::URI` and `Location::URI` serialize under the JS
//!   camelCase spelling, never emit the legacy acronym key, and accept the
//!   legacy key on deserialisation.

#[test]
fn Fn() {
	use Common::{
		Chat::DTO::Resource::ChatResource::Struct as ChatResource,
		LanguageFeature::DTO::{
			Location::Struct as Location,
			Range::Struct as Range,
		},
		Workspace::DTO::{
			FileEvent::FileRenamePair::Struct as FileRenamePair,
			Folder::{
				WorkspaceFolder::Struct as WorkspaceFolder,
				WorkspaceFolderRef::Struct as WorkspaceFolderRef,
			},
		},
	};
	use TestSupport::{RoundTrip, Wire};
	use url::Url;

	let Resource = ChatResource {
		URI:"file:///resource.md".to_string(),

		When:Some("chat".to_string()),

		SessionTypes:vec!["local".to_string()],
	};

	let Json = RoundTrip::Json::Fn(&Resource);

	assert_eq!(
		Wire::Key::Fn(&Json, "uri"),
		serde_json::json!("file:///resource.md")
	);

	Wire::Absent::Fn(&Json, "uRI");

	RoundTrip::Legacy::Fn(
		serde_json::json!({
			"sessionTypes": ["local"],
			"uRI": "file:///resource.md",
			"when": "chat"
		}),
		&Resource,
	);

	let Pair = FileRenamePair {
		OldURI:"file:///a.ts".to_string(),

		NewURI:"file:///b.ts".to_string(),
	};

	let Json = RoundTrip::Json::Fn(&Pair);

	assert_eq!(
		Wire::Key::Fn(&Json, "oldUri"),
		serde_json::json!("file:///a.ts")
	);

	assert_eq!(
		Wire::Key::Fn(&Json, "newUri"),
		serde_json::json!("file:///b.ts")
	);

	Wire::Absent::Fn(&Json, "oldURI");

	Wire::Absent::Fn(&Json, "newURI");

	RoundTrip::Legacy::Fn(
		serde_json::json!({
			"newURI": "file:///b.ts",
			"oldURI": "file:///a.ts"
		}),
		&Pair,
	);

	let Folder = WorkspaceFolder {
		URI:Url::parse("file:///workspace").expect("url"),

		Name:"workspace".to_string(),

		Index:0,
	};

	let Json = RoundTrip::Json::Fn(&Folder);

	assert_eq!(
		Wire::Key::Fn(&Json, "uri"),
		serde_json::json!("file:///workspace")
	);

	Wire::Absent::Fn(&Json, "uRI");

	RoundTrip::Legacy::Fn(
		serde_json::json!({
			"index": 0,
			"name": "workspace",
			"uRI": "file:///workspace"
		}),
		&Folder,
	);

	let FolderRef = WorkspaceFolderRef {
		URI:"file:///workspace".to_string(),

		Name:"workspace".to_string(),
	};

	let Json = RoundTrip::Json::Fn(&FolderRef);

	assert_eq!(
		Wire::Key::Fn(&Json, "uri"),
		serde_json::json!("file:///workspace")
	);

	Wire::Absent::Fn(&Json, "uRI");

	RoundTrip::Legacy::Fn(
		serde_json::json!({
			"name": "workspace",
			"uRI": "file:///workspace"
		}),
		&FolderRef,
	);

	let Place = Location {
		URI:Url::parse("file:///doc.ts").expect("url"),

		Range:Range {
			StartLineNumber:1,

			StartColumn:2,

			EndLineNumber:3,

			EndColumn:4,
		},
	};

	let Json = RoundTrip::Json::Fn(&Place);

	assert_eq!(
		Wire::Key::Fn(&Json, "uri"),
		serde_json::json!("file:///doc.ts")
	);

	Wire::Absent::Fn(&Json, "uRI");

	RoundTrip::Legacy::Fn(
		serde_json::json!({
			"range": {
				"endColumn": 4,
				"endLineNumber": 3,
				"startColumn": 2,
				"startLineNumber": 1
			},
			"uRI": "file:///doc.ts"
		}),
		&Place,
	);
}
