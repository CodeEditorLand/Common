//! # Window::DTO::Session::BrowserTab: one browser tab open in the workbench (proposed `window.browserTabs` surface)

/// One browser tab open in the workbench (proposed `window.browserTabs`
/// surface).
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionBrowserTab {
	/// The browser tab's identifier.
	#[serde(rename = "id", alias = "iD")]
	pub ID: String,

	/// The browser tab's URL.
	#[serde(rename = "url", alias = "uRL")]
	pub URL: String,

	/// The browser tab's display title.
	pub Title: String,

	/// The view column the tab occupies, when known.
	pub ViewColumn: Option<u32>,

	/// Whether the browser tab is active.
	pub Active: bool,

	/// The tab's opaque state payload.
	pub State: Option<Value>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;
