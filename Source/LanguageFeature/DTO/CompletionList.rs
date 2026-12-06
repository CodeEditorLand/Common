//! # CompletionListDTO
//!
//! Defines the Data Transfer Object for a list of completion items.
//!
//! Exports: `Struct`.

use serde::{Deserialize, Serialize};

use super::CompletionItemDTO::CompletionItemDTO;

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
