//! # UserInterface::DTO::InputBox: options for a user input box
//!
//! ## Contract
//!
//! - `Struct` holds the options for one input box: `Title`, `PlaceHolder`,
//!   `Value`, `Prompt`, `IsPassword` and `IgnoreFocusOut`.
//! - `MUST` serialize the fields `camelCase` and omit every `Option` field that
//!   is `None` (mechanism: `#[serde(rename_all = "camelCase")]` and
//!   `#[serde(skip_serializing_if = "Option::is_none")]`).
//!
//! ## Limits
//!
//! - Does not validate the input: the UI provider owns validation.
//! - Does not mask the field itself: `IsPassword` is a flag the host reads.

use serde::{Deserialize, Serialize};

/// All options for one user input box.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// An optional title for the input box window.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Title:Option<String>,

	/// Placeholder text to show in the input field when it is empty.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub PlaceHolder:Option<String>,

	/// An initial value to populate in the input field.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Value:Option<String>,

	/// A descriptive prompt message shown to the user.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Prompt:Option<String>,

	/// If `true`, the input will be masked (e.g., for passwords).
	#[serde(skip_serializing_if = "Option::is_none")]
	pub IsPassword:Option<bool>,

	/// If `true`, the input box will not close when it loses focus.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub IgnoreFocusOut:Option<bool>,
}
