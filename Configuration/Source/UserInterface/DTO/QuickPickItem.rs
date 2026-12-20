//! # UserInterface::DTO::QuickPickItem: one selectable item in a quick pick
//!
//! ## Contract
//!
//! - `Struct` holds one item: `Label` (always serialized), plus the optional
//!   `Description`, `Detail`, `Picked` and `AlwaysShow`.
//! - `MUST` serialize the fields `camelCase` and omit every `Option` field that
//!   is `None` (mechanism: `#[serde(rename_all = "camelCase")]` and
//!   `#[serde(skip_serializing_if = "Option::is_none")]`).
//!
//! ## Limits
//!
//! - Does not filter or order the list: the quick pick host owns matching and
//!   ordering.
//! - `Picked` and `AlwaysShow` are hints; this file does not enforce them.

use serde::{Deserialize, Serialize};

/// One selectable item in a quick pick list.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// The primary text label for the item.
	pub Label:String,

	/// An optional description shown in a separate column to the right of the
	/// label.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Description:Option<String>,

	/// An optional detail text shown underneath the label.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Detail:Option<String>,

	/// If `true`, this item will be initially selected.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Picked:Option<bool>,

	/// If `true`, this item will always be shown at the top of the list, even
	/// when filtering.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub AlwaysShow:Option<bool>,
}
