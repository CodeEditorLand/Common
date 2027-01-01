//! # LanguageFeature::DTO::CompletionList: a completion result list
//!
//! ## Contract
//!
//! - `DTOCompletionList`: serializable completion list analogous to
//!   `vscode.CompletionList`, with camelCase wire keys.
//! - `MUST NOT` emit `IsIncomplete` when it is false (mechanism:
//!   `skip_serializing_if`); an absent field deserializes as `false`
//!   (mechanism: `serde(default)`).
//!
//! ## Limits
//!
//! - Nothing at this level: serializable data struct; the provider owns list
//!   construction.

/// A serializable struct representing a list of completion items, analogous to
/// `vscode.CompletionList`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DTOCompletionList {
	/// The completion items.
	pub Suggestions: Vec<CompletionItem::DTOCompletionItem>,

	/// A flag indicating if this completion list is incomplete.
	#[serde(default, skip_serializing_if = "std::ops::Not::not")]
	pub IsIncomplete: bool,
}

use serde::{Deserialize, Serialize};

use super::CompletionItem;
