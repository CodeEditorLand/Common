//! # Common::Test::Wire::SourceControl::Create_RootUri_Helper_Alias_Round_Trips
//!
//! ## Contract
//!
//! - `Create::Struct` serializes `id` and `rootUri` through
//!   `URLSerializationHelper`, omits `handle` when `None`, and accepts the
//!   legacy `iD`/`rootURI` spellings.

#[test]
fn Fn() {
	use Common::SourceControlManagement::DTO::Create::Struct as Create;
	use TestSupport::{RoundTrip, Wire};
	use url::Url;

	let Made = Create {
		ID:"git".to_string(),

		Label:"Git".to_string(),

		RootURI:Url::parse("file:///workspace").expect("url"),

		Handle:Some(5),
	};

	let Json = RoundTrip::Json::Fn(&Made);

	assert_eq!(Wire::Key::Fn(&Json, "id"), serde_json::json!("git"));

	assert_eq!(
		Wire::Key::Fn(&Json, "rootUri"),
		serde_json::json!("file:///workspace")
	);

	assert_eq!(Wire::Key::Fn(&Json, "handle"), serde_json::json!(5));

	Wire::Absent::Fn(&Json, "iD");

	Wire::Absent::Fn(&Json, "rootURI");

	RoundTrip::Legacy::Fn(
		serde_json::json!({
			"handle": 5,
			"iD": "git",
			"label": "Git",
			"rootURI": "file:///workspace"
		}),
		&Made,
	);

	let No_Handle = Create {
		ID:"hg".to_string(),

		Label:"Mercurial".to_string(),

		RootURI:Url::parse("file:///repo").expect("url"),

		Handle:None,
	};

	Wire::Absent::Fn(&RoundTrip::Json::Fn(&No_Handle), "handle");
}
