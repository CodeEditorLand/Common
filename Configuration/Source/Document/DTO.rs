//! # Document::DTO: document content-change and metadata data transfer objects
//!
//! ## Contract
//!
//! - `ModelContentChange`: one text change (`range`, `text`) matching the
//!   Mountain `RPCModelContentChangeDTO` wire shape; `Range` reuses the
//!   zero-based `LanguageFeature::DTO::Range::Struct`.
//! - `TextDocumentInfo`: open-document metadata (`uri`, `version`,
//!   `language_id`) matching the Mountain `RPC::Workspace::TextDocumentInfo`
//!   wire shape.
//! - `MUST` serialize the fields `camelCase`; `TextDocumentInfo` keeps the
//!   wire's literal `language_id` key (mechanism: `#[serde(rename_all =
//!   "camelCase")]` and `#[serde(rename = ...)]`).
//!
//! ## Limits
//!
//! - Does not validate ranges, URIs or language identifiers: the document
//!   provider owns validation.
//! - Does not track document contents or changes; these are plain carriers.

use serde::{Deserialize, Serialize};

use crate::LanguageFeature::DTO::Range::Struct as RangeDTO;

/// One text change: the range to replace and the new text to insert.
///
/// `Text` may be empty for a deletion and `Range` may be empty for an
/// insertion.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ModelContentChange {
	/// The range of text to replace.
	pub Range:RangeDTO,

	/// The new text to insert (may be empty for a deletion).
	pub Text:String,
}

/// Open document metadata: URI, version and language identifier.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TextDocumentInfo {
	/// Document URI.
	#[serde(rename = "uri")]
	pub URI:String,

	/// Document version number.
	pub Version:i32,

	/// Language identifier of the document.
	#[serde(rename = "language_id")]
	pub LanguageID:String,
}
