//! # SourceControlManagement::DTO::InputBox: the commit box
//!
//! ## Contract
//!
//! - `Struct`: the serializable state of one provider's commit message box:
//!   `Value`, optional `Placeholder`, `Visible` and `Enabled`.
//! - `MUST` serialize the fields `camelCase` and omit `Placeholder` when it is
//!   `None` (mechanism: `#[serde(rename_all = "camelCase")]` and
//!   `#[serde(skip_serializing_if = "Option::is_none")]`).
//! - `MUST` default `Visible` to `false` when the wire omits it (mechanism:
//!   `#[serde(default)]`).
//! - `MUST` default `Enabled` to `true` when the wire omits it (mechanism:
//!   `#[serde(default = "DefaultEnabled")]`), matching the ext host
//!   `SourceControlInputBox.enabled` initial state.
//!
//! ## Limits
//!
//! - Does not validate or update the box: the source control provider owns box
//!   updates.

use serde::{Deserialize, Serialize};

/// Serde default for `Enabled`: an input box is editable until the extension
/// disables it.
fn DefaultEnabled() -> bool { true }

/// The state of one provider's commit message box.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The current text content of the input box.
	pub Value:String,

	/// Placeholder text to show when the input box is empty.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Placeholder:Option<String>,

	/// Whether the input box is currently visible.
	#[serde(default)]
	pub Visible:bool,

	/// Whether the input box accepts user input.
	#[serde(default = "DefaultEnabled")]
	pub Enabled:bool,
}
