//! # Chat::DTO::Resource::ChatStatusItem: One chat status item

/// One chat status item.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ResourceChatStatusItem {
	/// The item's identifier.
	#[serde(rename = "id", alias = "iD")]
	pub ID: String,

	/// The text shown for the item.
	pub Text: Option<String>,

	/// Optional human-readable details.
	pub Detail: Option<String>,

	/// Whether the item is shown as busy.
	pub Busy: bool,

	/// The item's severity.
	pub Severity: Option<u8>,

	/// The command invoked when the item is selected.
	pub Command: Option<Value>,

	/// Accessibility information for the item.
	pub AccessibilityInformation: Option<Value>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
