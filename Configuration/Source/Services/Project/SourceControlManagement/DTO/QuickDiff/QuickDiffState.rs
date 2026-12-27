//! # SourceControlManagement::DTO::QuickDiff::QuickDiffState: One quick-diff result

/// One quick-diff result.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The URI of the modified resource.
	#[serde(rename = "modifiedUri", alias = "modifiedURI")]
	pub ModifiedURI:String,

	/// The URI of the original resource, when one exists.
	#[serde(rename = "originalUri", alias = "originalURI")]
	pub OriginalURI:Option<String>,

	/// The opaque changes between the original and the modified resource.
	pub Changes:Vec<Value>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Wire-shape tests for the quick-diff state DTO.
#[cfg(test)]
mod Test {
	use super::Struct;

	/// `ModifiedURI` and `OriginalURI` serialise as `modifiedUri` and
	/// `originalUri`; the legacy `*URI` spellings still deserialise.
	#[test]
	fn UriFieldsUseCamelCaseWireNames() {
		let State = Struct {
			ModifiedURI:"file:///modified.ts".to_string(),

			OriginalURI:Some("file:///original.ts".to_string()),

			Changes:vec![serde_json::json!({ "modified": "x" })],
		};

		let Json = serde_json::to_value(&State).expect("serialise");

		assert_eq!(Json["modifiedUri"], "file:///modified.ts");

		assert_eq!(Json["originalUri"], "file:///original.ts");

		assert!(Json.get("modifiedURI").is_none());

		assert!(Json.get("originalURI").is_none());

		let Legacy:Struct = serde_json::from_value(serde_json::json!({
			"changes": [{ "modified": "x" }],
			"modifiedURI": "file:///modified.ts",
			"originalURI": "file:///original.ts"
		}))
		.expect("legacy spelling");

		assert_eq!(Legacy, State);
	}
}
