//! # Window::DTO::Session::InputBoxSession: The observable state of a live input-box controller session

/// The observable state of a live input-box controller session
/// (`window.createInputBox`).
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// The host-assigned session identifier.
	pub ID:u32,

	/// The current value.
	pub Value:String,

	/// The session's title.
	pub Title:Option<String>,

	/// The session's placeholder.
	pub PlaceHolder:Option<String>,

	/// The session's prompt.
	pub Prompt:Option<String>,

	/// Whether the value is masked.
	pub Password:bool,

	/// The current validation message, when one is shown.
	pub ValidationMessage:Option<String>,

	/// The validation severity (VS Code `InputBoxValidationSeverity`).
	pub Severity:Option<u8>,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
