//! # UserInterface::DTO::Message: options for a user-facing message
//!
//! ## Contract
//!
//! - `DTOMessageRow` holds the options for one message: `Title`, `IsModal`,
//!   `Detail`, `ItemList` (the action button titles), `UseCustom` and
//!   `NotificationID`.
//! - `MUST` serialize the fields `camelCase` and omit every `Option` field that
//!   is `None` (mechanism: `#[serde(rename_all = "camelCase")]` and
//!   `#[serde(skip_serializing_if = "Option::is_none")]`).
//! - `UseCustom` and `NotificationID` mirror the ext-host
//!   `MainThreadMessageOptions.useCustom` / `notificationId` fields. They are
//!   additive optional pass-through hints: `NotificationID` serializes under
//!   the exact wire name `notificationId`, and a message built without them
//!   serializes exactly as before (mechanism: `Option` + explicit
//!   `#[serde(rename = "notificationId")]`).
//!
//! ## Limits
//!
//! - Does not validate the message or choose a button: the UI provider owns
//!   both.
//! - `ItemList` carries button titles only: no identifiers and no callbacks.
//! - Does not render a custom notification or deduplicate by `NotificationID`:
//!   the host decides whether either hint has any effect.

/// All options for one message shown via `ShowMessage`.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct DTOMessageRow {
	/// An optional title for the message dialog window.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Title: Option<String>,

	/// If `true`, the message will be modal, blocking interaction with the
	/// rest of the UI until it is dismissed.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub IsModal: Option<bool>,

	/// Optional, more detailed text to display in the message body.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Detail: Option<String>,

	/// A list of string titles for action buttons to display on the message.
	/// The selected button's title is returned by the `ShowMessage` effect.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub ItemList: Option<Vec<String>>,

	/// If `true`, the ext host asked for a custom notification renderer
	/// (VS Code `MainThreadMessageOptions.useCustom`).
	#[serde(skip_serializing_if = "Option::is_none")]
	pub UseCustom: Option<bool>,

	/// Optional identifier correlating the notification with its ext-host
	/// source (VS Code `MainThreadMessageOptions.notificationId`). Serialized
	/// under the exact wire name `notificationId`.
	#[serde(
		rename = "notificationId",
		alias = "notificationID",
		skip_serializing_if = "Option::is_none"
	)]
	pub NotificationID: Option<String>,
}

use serde::{Deserialize, Serialize};
