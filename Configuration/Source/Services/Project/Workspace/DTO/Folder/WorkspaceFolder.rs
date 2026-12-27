//! # Workspace::DTO::Folder::WorkspaceFolder: One workspace folder in typed form

/// One workspace folder in typed form.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The folder's URI.
	#[serde(rename = "uri", alias = "uRI", with = "URLSerializationHelper")]
	pub URI:Url,

	/// The folder's display name.
	pub Name:String,

	/// The folder's zero-based index in the workspace.
	pub Index:usize,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;

/// Wire-shape tests for the typed workspace-folder DTO.
#[cfg(test)]
mod Test {
	use url::Url;

	use super::Struct;

	/// The URL helper serialises the URI string under `uri`, round-trips, and
	/// accepts the legacy `uRI` spelling on deserialisation.
	#[test]
	fn UriFieldUsesCamelCaseWireNameAndRoundTripsThroughHelper() {
		let Folder = Struct {
			URI:Url::parse("file:///workspace").expect("url"),

			Name:"workspace".to_string(),

			Index:0,
		};

		let Json = serde_json::to_value(&Folder).expect("serialise");

		assert_eq!(Json["uri"], "file:///workspace");

		assert!(Json.get("uRI").is_none());

		let Decoded:Struct = serde_json::from_value(Json).expect("round trip");

		assert_eq!(Decoded, Folder);

		let Legacy:Struct = serde_json::from_value(serde_json::json!({
			"index": 0,
			"name": "workspace",
			"uRI": "file:///workspace"
		}))
		.expect("legacy spelling");

		assert_eq!(Legacy, Folder);
	}
}
