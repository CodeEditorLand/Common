//! # UserInterface::DTO::Message: options for a user-facing message
//!
//! ## Contract
//!
//! - `Struct` holds the options for one message: `Title`, `IsModal`, `Detail`
//!   and `ItemList` (the action button titles).
//! - `MUST` serialize the fields `camelCase` and omit every `Option` field that
//!   is `None` (mechanism: `#[serde(rename_all = "camelCase")]` and
//!   `#[serde(skip_serializing_if = "Option::is_none")]`).
//!
//! ## Limits
//!
//! - Does not validate the message or choose a button: the UI provider owns
//!   both.
//! - `ItemList` carries button titles only: no identifiers and no callbacks.

use serde::{Deserialize, Serialize};

/// All options for one message shown via `ShowMessage`.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// An optional title for the message dialog window.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Title:Option<String>,

	/// If `true`, the message will be modal, blocking interaction with the
	/// rest of the UI until it is dismissed.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub IsModal:Option<bool>,

	/// Optional, more detailed text to display in the message body.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Detail:Option<String>,

	/// A list of string titles for action buttons to display on the message.
	/// The selected button's title is returned by the `ShowMessage` effect.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub ItemList:Option<Vec<String>>,
}
