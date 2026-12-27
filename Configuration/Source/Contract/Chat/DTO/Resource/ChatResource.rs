//! # Chat::DTO::Resource::ChatResource: A chat-related resource (`ChatResource`)

/// A chat-related resource (`ChatResource`).
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The URI of the resource file.
	#[serde(rename = "uri", alias = "uRI")]
	pub URI:String,

	/// Optional `when` condition for offering the resource.
	pub When:Option<String>,

	/// Session types for which the resource is offered.
	pub SessionTypes:Vec<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Wire-shape tests for the chat-resource DTO.
#[cfg(test)]
mod Test {
	use super::Struct;

	/// `URI` serialises as `uri` and the legacy `uRI` spelling still
	/// deserialises.
	#[test]
	fn UriFieldUsesCamelCaseWireName() {
		let Resource = Struct {
			URI:"file:///resource.md".to_string(),

			When:Some("chat".to_string()),

			SessionTypes:vec!["local".to_string()],
		};

		let Json = serde_json::to_value(&Resource).expect("serialise");

		assert_eq!(Json["uri"], "file:///resource.md");

		assert!(Json.get("uRI").is_none());

		let Legacy:Struct = serde_json::from_value(serde_json::json!({
			"sessionTypes": ["local"],
			"uRI": "file:///resource.md",
			"when": "chat"
		}))
		.expect("legacy spelling");

		assert_eq!(Legacy, Resource);
	}
}
