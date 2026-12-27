//! # Window::DTO::Session::BrowserTab: One browser tab open in the workbench (proposed `window.browserTabs`

/// One browser tab open in the workbench (proposed `window.browserTabs`
/// surface).
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The browser tab's identifier.
	#[serde(rename = "id", alias = "iD")]
	pub ID:String,

	/// The browser tab's URL.
	#[serde(rename = "url", alias = "uRL")]
	pub URL:String,

	/// The browser tab's display title.
	pub Title:String,

	/// The view column the tab occupies, when known.
	pub ViewColumn:Option<u32>,

	/// Whether the browser tab is active.
	pub Active:bool,

	/// The tab's opaque state payload.
	pub State:Option<Value>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;

/// Wire-shape tests for the browser-tab DTO.
#[cfg(test)]
mod Test {
	use super::Struct;

	/// `ID` and `URL` serialise as `id` and `url`, and the legacy `iD` / `uRL`
	/// spellings still deserialise.
	#[test]
	fn IdAndUrlFieldsUseCamelCaseWireNames() {
		let Tab = Struct {
			ID:"tab-1".to_string(),

			URL:"https://example.test/".to_string(),

			Title:"Example".to_string(),

			ViewColumn:Some(1),

			Active:true,

			State:None,
		};

		let Json = serde_json::to_value(&Tab).expect("serialise");

		assert_eq!(Json["id"], "tab-1");

		assert_eq!(Json["url"], "https://example.test/");

		assert!(Json.get("iD").is_none());

		assert!(Json.get("uRL").is_none());

		let Decoded:Struct = serde_json::from_value(Json).expect("round trip");

		assert_eq!(Decoded, Tab);

		let Legacy:Struct = serde_json::from_value(serde_json::json!({
			"iD": "tab-1",
			"uRL": "https://example.test/",
			"title": "Example",
			"viewColumn": 1,
			"active": true,
			"state": null
		}))
		.expect("legacy spelling");

		assert_eq!(Legacy, Tab);
	}
}
