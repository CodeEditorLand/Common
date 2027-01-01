//! # UserInterface::DTO::QuickPickItem: one selectable item in a quick pick
//!
//! ## Contract
//!
//! - `DTOQuickPickItem` holds one item: `Label` (always serialized), plus the
//!   optional `Description`, `Detail`, `Picked`, `AlwaysShow`, `Kind`,
//!   `IconPath`, `Buttons`, `Tooltip`, `ResourceURI` and `Handle`.
//! - `MUST` serialize the fields `camelCase` and omit every `Option` field that
//!   is `None` (mechanism: `#[serde(rename_all = "camelCase")]` and
//!   `#[serde(skip_serializing_if = "Option::is_none")]`).
//! - `Kind` is the VS Code `QuickPickItemKind` wire discriminant (`"item"` or
//!   `"separator"`) and `MUST` serialize under the wire name `type`, which the
//!   Sky quick-input bridge reads (`Raw?.type === "separator"`); `IconPath`,
//!   `Buttons`, `Tooltip` and `ResourceURI` keep the shapes that bridge maps
//!   (`{ id }` ThemeIcon or URI components for icons, button DTOs with
//!   `handle`/`iconPath`/`iconPathDto`/`tooltip`/`location`, string or
//!   MarkdownString tooltips, URI components or strings for resources), and
//!   `Handle` is the host-assigned numeric item handle used to resolve
//!   active/selected items (mechanism: field types and `serde` renames).
//! - The six extended fields are additive: every one is `Option` and omitted
//!   while `None`, so an item built from only the historic fields serializes
//!   byte-identically. Rust struct literals must name the new fields or end
//!   with `..Default::default()` (mechanism: `Default` derive).
//!
//! ## Limits
//!
//! - Does not filter or order the list: the quick pick host owns matching and
//!   ordering.
//! - `Picked` and `AlwaysShow` are hints; this file does not enforce them.
//! - `IconPath`, `Buttons`, `Tooltip` and `ResourceURI` stay opaque `Value`s:
//!   this file declares no extra serde DTOs for the varying ThemeIcon, URI,
//!   markdown and button shapes and does not validate them.
//! - `Kind` is an open string rather than a closed enum, so an unknown kind
//!   round-trips instead of being refused; the host decides how to render it.

/// One selectable item in a quick pick list.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct DTOQuickPickItem {
	/// The primary text label for the item.
	pub Label: String,

	/// An optional description shown in a separate column to the right of the
	/// label.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Description: Option<String>,

	/// An optional detail text shown underneath the label.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Detail: Option<String>,

	/// If `true`, this item will be initially selected.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Picked: Option<bool>,

	/// If `true`, this item will always be shown at the top of the list, even
	/// when filtering.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub AlwaysShow: Option<bool>,

	/// The item kind: `"item"` for a regular entry or `"separator"` for a
	/// section header (VS Code `QuickPickItemKind`). Serialized as `type`, the
	/// wire name the Sky quick-input bridge reads.
	#[serde(
		rename = "type",
		alias = "kind",
		skip_serializing_if = "Option::is_none"
	)]
	pub Kind: Option<String>,

	/// Optional icon: a ThemeIcon (`{ "id": "..." }`) or a URI component /
	/// `{ "dark", "light" }` pair, passed through as-is.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub IconPath: Option<Value>,

	/// Optional inline action buttons (button DTOs with `handle`,
	/// `iconPath`/`iconPathDto`, `tooltip`, `location`, `toggle`, ...).
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Buttons: Option<Vec<Value>>,

	/// Optional tooltip: a plain string or a MarkdownString-shaped object.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Tooltip: Option<Value>,

	/// Optional resource URI the item represents (serialized URI components
	/// or a URI string).
	#[serde(
		rename = "resourceUri",
		alias = "resourceURI",
		skip_serializing_if = "Option::is_none"
	)]
	pub ResourceURI: Option<Value>,

	/// Optional host-assigned numeric item handle.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Handle: Option<u32>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
