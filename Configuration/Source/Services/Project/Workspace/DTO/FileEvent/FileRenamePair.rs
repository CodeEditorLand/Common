//! # Workspace::DTO::FileEvent::FileRenamePair: One old/new URI pair of a rename event

/// One old/new URI pair of a rename event.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The URI before the rename.
	#[serde(rename = "oldUri", alias = "oldURI")]
	pub OldURI:String,

	/// The URI after the rename.
	#[serde(rename = "newUri", alias = "newURI")]
	pub NewURI:String,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;

/// Wire-shape tests for the rename-pair DTO.
#[cfg(test)]
mod Test {
	use super::Struct;

	/// Both URI fields serialise under the JS camelCase spelling and accept the
	/// legacy serde-derived acronym spelling on deserialisation.
	#[test]
	fn UriFieldsUseCamelCaseWireNames() {
		let Pair = Struct {
			OldURI:"file:///a.ts".to_string(),

			NewURI:"file:///b.ts".to_string(),
		};

		let Json = serde_json::to_value(&Pair).expect("serialise");

		assert_eq!(
			Json,
			serde_json::json!({ "oldUri": "file:///a.ts", "newUri": "file:///b.ts" })
		);

		assert!(Json.get("oldURI").is_none());

		assert!(Json.get("newURI").is_none());

		let Decoded:Struct = serde_json::from_value(Json).expect("round trip");

		assert_eq!(Decoded, Pair);

		let Legacy:Struct = serde_json::from_value(serde_json::json!({
			"newURI": "file:///b.ts",
			"oldURI": "file:///a.ts"
		}))
		.expect("legacy spelling");

		assert_eq!(Legacy, Pair);
	}
}
