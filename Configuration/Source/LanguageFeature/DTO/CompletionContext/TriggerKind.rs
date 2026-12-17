//! # LanguageFeature::DTO::CompletionContext::TriggerKind: what started it
//!
//! ## What this is
//!
//! The completion trigger kind enum: `TriggerCharacter` (1) or `Invoke` (2).
//! The discriminants are the wire contract.
//!
//! ## What it refuses
//!
//! - Nothing at this level: serde rejects any discriminant other than the two
//!   named variants.

use serde::{Deserialize, Serialize};

/// The reason why code completion was triggered.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {
	/// Completion was triggered by typing a trigger character.
	TriggerCharacter = 1,

	/// Completion was triggered explicitly by a command.
	Invoke = 2,
}
