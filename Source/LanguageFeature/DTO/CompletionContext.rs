//! # LanguageFeature::DTO::CompletionContext: why a completion was asked for
//!
//! Exports: `Struct`.

use serde::{Deserialize, Serialize};

use super::CompletionContext::TriggerKind;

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
