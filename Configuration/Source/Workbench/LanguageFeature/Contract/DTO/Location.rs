//! # LanguageFeature::DTO::Location: a URI plus a range
//!
//! ## Contract
//!
//! - `Struct`: serializable location analogous to `vscode.Location`, with
//!   camelCase wire keys; `URI` is serialized through `URLSerializationHelper`.
//!
//! ## Limits
//!
//! - Nothing at this level: serializable data struct; the provider owns
//!   location construction.

/// A serializable struct representing a location, analogous to
/// `vscode.Location`. It is a core building block for features like "Go to
/// Definition" and "Find All References".
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The URI of the resource.
	#[serde(rename = "uri", alias = "uRI", with = "URLSerializationHelper")]
	pub URI:Url,

	/// The range within the resource.
	pub Range:Range::Struct,
}

use serde::{Deserialize, Serialize};
use url::Url;

use super::Range;
use crate::Utility::URLSerializationHelper;

/// Wire-shape tests for the location DTO.
#[cfg(test)]
mod Test {
	use url::Url;

	use super::Struct;
	use crate::LanguageFeature::DTO::Range::Struct as RangeStruct;

	/// The URL helper serialises the URI string under `uri`, round-trips, and
	/// accepts the legacy `uRI` spelling on deserialisation.
	#[test]
	fn UriFieldUsesCamelCaseWireNameAndRoundTripsThroughHelper() {
		let Location = Struct {
			URI:Url::parse("file:///doc.ts").expect("url"),

			Range:RangeStruct {
				StartLineNumber:1,

				StartColumn:2,

				EndLineNumber:3,

				EndColumn:4,
			},
		};

		let Json = serde_json::to_value(&Location).expect("serialise");

		assert_eq!(Json["uri"], "file:///doc.ts");

		assert!(Json.get("uRI").is_none());

		let Decoded:Struct = serde_json::from_value(Json).expect("round trip");

		assert_eq!(Decoded.URI, Location.URI);

		assert_eq!(Decoded.Range.StartLineNumber, 1);

		let Legacy:Struct = serde_json::from_value(serde_json::json!({
			"uRI": "file:///doc.ts",
			"range": {
				"startLineNumber": 1,
				"startColumn": 2,
				"endLineNumber": 3,
				"endColumn": 4
			}
		}))
		.expect("legacy spelling");

		assert_eq!(Legacy.URI, Location.URI);

		assert_eq!(Legacy.Range.StartColumn, 2);
	}
}
