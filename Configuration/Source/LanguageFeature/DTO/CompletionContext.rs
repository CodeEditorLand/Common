//! # LanguageFeature::DTO::CompletionContext: why a completion was asked for
//!
//! ## What this is
//!
//! The completion request context, analogous to `vscode.CompletionContext`:
//! the `TriggerKind` and an optional trigger character.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the completion
//!   provider owns request validation.

use serde::{Deserialize, Serialize};

/// The context in which a completion was requested, analogous to
/// `vscode.CompletionContext`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The kind of trigger that initiated the completion request.
	pub TriggerKind:TriggerKind::Enum,

	/// The character that triggered the completion request, if any.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub TriggerCharacter:Option<String>,
}

/// The reason why code completion was triggered.
pub mod TriggerKind;
