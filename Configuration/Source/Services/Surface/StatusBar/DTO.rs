//! # StatusBar::DTO: one status bar item
//!
//! ## Contract
//!
//! - `StatusBarDTORow`: the complete serializable state of one status bar item:
//!   `EntryIdentifier`, `ItemIdentifier`, `ExtensionIdentifier`, `Name`,
//!   `Text`, `Tooltip`, `HasTooltipProvider`, `Command`, `Color`,
//!   `BackgroundColor`, `IsAlignedLeft`, `Priority` and
//!   `AccessibilityInformation`.
//! - `MUST` serialize the fields `camelCase` and omit every `Option` field that
//!   is `None` (mechanism: `#[serde(rename_all = "camelCase")]` and
//!   `#[serde(skip_serializing_if = "Option::is_none")]`).
//! - `MUST` always serialize `HasTooltipProvider` and `IsAlignedLeft`: both are
//!   plain `bool` fields with no skip attribute.
//!
//! ## Limits
//!
//! - Does not render or validate the item: the status bar host owns rendering
//!   and validation.
//! - `Tooltip`, `Command`, `Color`, `BackgroundColor` and
//!   `AccessibilityInformation` are opaque JSON values; this file does not
//!   model their shapes.

/// The complete state of a single status bar item.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct StatusBarDTORow {
	/// An internal, host-generated unique ID for this entry instance.
	pub EntryIdentifier: String,

	/// The identifier of the status bar item, as provided by the extension.
	pub ItemIdentifier: String,

	/// The identifier of the extension that owns this status bar item.
	pub ExtensionIdentifier: String,

	/// An optional name for the status bar item, used for identification.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Name: Option<String>,

	/// The text to be displayed for this item (can include icons like
	/// `$(icon)`).
	pub Text: String,

	/// The tooltip to show when hovering over the item. Can be a simple string
	/// or a complex `IMarkdownStringDTO`.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Tooltip: Option<Value>,

	/// A flag indicating if the extension host has a dynamic tooltip provider
	/// for this item, requiring a reverse RPC call to resolve.
	pub HasTooltipProvider: bool,

	/// The command to execute when the item is clicked. Serialized
	/// `CommandDTO`.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Command: Option<Value>,

	/// The foreground color for this item. Serialized `string | ThemeColor`.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Color: Option<Value>,

	/// The background color for this item. Serialized `ThemeColor`.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub BackgroundColor: Option<Value>,

	/// If `true`, the item is aligned to the left of the status bar.
	pub IsAlignedLeft: bool,

	/// The priority of this item. Higher numbers are shown more to the left
	/// (for left-aligned items) or more to the right (for right-aligned
	/// items).
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Priority: Option<f64>,

	/// Accessibility information for screen readers. Serialized
	/// `AccessibilityInformation`.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub AccessibilityInformation: Option<Value>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
