//! # LanguageFeature::DTO::CompletionContext: why a completion was asked for
//!
//! ## Contract
//!
//! - `DTOCompletionContext`: serializable completion request context with a
//!   `TriggerKind` and an optional `TriggerCharacter`; camelCase wire keys.
//! - `TriggerKind::CompletionContextTriggerKind`: trigger kind with wire
//!   discriminants `TriggerCharacter = 1` and `Invoke = 2`.
//! - `MUST NOT` emit `TriggerCharacter` when it is `None` (mechanism:
//!   `skip_serializing_if`).
//! - Refuses a trigger discriminant other than the two named variants
//!   (mechanism: serde enum deserialization).
//!
//! ## Limits
//!
//! - Nothing at this level: serializable data struct; the completion provider
//!   owns request validation.

/// The context in which a completion was requested, analogous to
/// `vscode.CompletionContext`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DTOCompletionContext {
	/// The kind of trigger that initiated the completion request.
	pub TriggerKind: TriggerKind::CompletionContextTriggerKind,

	/// The character that triggered the completion request, if any.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub TriggerCharacter: Option<String>,
}

/// Completion trigger kind enum and its wire discriminants.
pub mod TriggerKind {
	//! # LanguageFeature::DTO::CompletionContext::TriggerKind: what started it
	//!
	//! ## Contract
	//!
	//! - `CompletionContextTriggerKind`: trigger kind with wire discriminants
	//!   `TriggerCharacter = 1` and `Invoke = 2`.
	//! - Refuses any discriminant other than the two named variants (mechanism:
	//!   serde enum deserialization).
	//!
	//! ## Limits
	//!
	//! - No helper predicates or conversions; callers match the variants.

	/// The reason why code completion was triggered.
	#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
	pub enum CompletionContextTriggerKind {
		/// Completion was triggered by typing a trigger character.
		TriggerCharacter = 1,

		/// Completion was triggered explicitly by a command.
		Invoke = 2,
	}

	use serde::{Deserialize, Serialize};
}

use serde::{Deserialize, Serialize};
