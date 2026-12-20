//! # UserInterface::DTO::QuickPick: options for a quick pick list
//!
//! ## Contract
//!
//! - `Struct` holds the options for one quick pick: `Title`, `PlaceHolder`,
//!   `CanPickMany` and `IgnoreFocusOut`.
//! - `MUST` serialize the fields `camelCase` and omit every `Option` field that
//!   is `None` (mechanism: `#[serde(rename_all = "camelCase")]` and
//!   `#[serde(skip_serializing_if = "Option::is_none")]`).
//!
//! ## Limits
//!
//! - Does not carry the items themselves: the list is a separate argument of
//!   `ShowQuickPick` (`QuickPickItem::Struct`).
//! - Does not validate the options: the UI provider owns validation.

use serde::{Deserialize, Serialize};

/// All options for one quick pick list.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// An optional title for the quick pick window.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Title:Option<String>,

	/// Placeholder text to show in the filter input box when it is empty.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub PlaceHolder:Option<String>,

	/// If `true`, the user can select more than one item.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub CanPickMany:Option<bool>,

	/// If `true`, the quick pick will not close when it loses focus.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub IgnoreFocusOut:Option<bool>,
}
