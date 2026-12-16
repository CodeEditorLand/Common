//! # LanguageFeature::DTO::CompletionContext::TriggerKind: what started it
//!
//! The discriminants are the wire contract.
//!
//! Exports: `Enum`.

use serde::{Deserialize, Serialize};

/// The reason why code completion was triggered.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {
	/// Completion was triggered by typing a trigger character.
	TriggerCharacter = 1,

	/// Completion was triggered explicitly by a command.
	Invoke = 2,
}
