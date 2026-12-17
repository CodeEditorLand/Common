//! # CompletionListDTO
//!
//! ## What this is
//!
//! The serializable completion list, analogous to `vscode.CompletionList`: the
//! suggestions and the `IsIncomplete` flag (omitted when false).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the provider owns
//!   list construction.

use serde::{Deserialize, Serialize};

use super::CompletionItem;

/// A serializable struct representing a list of completion items, analogous to
/// `vscode.CompletionList`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The completion items.
	pub Suggestions:Vec<CompletionItem::Struct>,

	/// A flag indicating if this completion list is incomplete.
	#[serde(default, skip_serializing_if = "std::ops::Not::not")]
	pub IsIncomplete:bool,
}
