//! # LanguageFeature::DTO::CompletionItem: a completion suggestion
//!
//! ## Contract
//!
//! - `DTOCompletionItem`: serializable completion item analogous to
//!   `vscode.CompletionItem`, with camelCase wire keys.
//! - `MUST NOT` emit an optional field when it is `None` (mechanism:
//!   `skip_serializing_if`).
//!
//! ## Limits
//!
//! - Nothing at this level: serializable data struct; the completion provider
//!   owns item construction.

/// A serializable struct representing a single completion item, analogous to
/// `vscode.CompletionItem`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DTOCompletionItem {
	/// The label of this completion item.
	// Can be string or a CompletionItemLabel object
	pub Label: Value,

	/// The kind of this completion item.
	// Corresponds to vscode.CompletionItemKind enum
	pub Kind: u32,

	/// A human-readable string with additional information about this item.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Detail: Option<String>,

	/// A human-readable string that represents a doc-comment.
	#[serde(skip_serializing_if = "Option::is_none")]
	// string or MarkdownString::DTOMarkdownString
	pub Documentation: Option<Value>,

	/// A string that should be used when comparing this item with other items.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub SortText: Option<String>,

	/// A string that should be used when filtering a set of completion items.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub FilterText: Option<String>,

	/// A string or snippet that should be inserted in a document when
	/// selecting this completion.
	#[serde(skip_serializing_if = "Option::is_none")]
	// string or SnippetString DTO
	pub InsertText: Option<Value>,

	/// A range of text that should be replaced by this completion item.
	#[serde(skip_serializing_if = "Option::is_none")]
	// Range::DTORange or { inserting: Range::DTORange, replacing:
	// Range::DTORange }
	pub Range: Option<Value>,

	/// An optional array of additional text edits that are applied when
	/// selecting this completion.
	#[serde(skip_serializing_if = "Option::is_none")]
	// Vec<TextEdit::DTOTextEdit>
	pub AdditionalTextEdits: Option<Vec<Value>>,

	/// A command that should be executed after inserting this completion.
	#[serde(skip_serializing_if = "Option::is_none")]
	// command object
	pub Command: Option<Value>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
