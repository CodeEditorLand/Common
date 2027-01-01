//! # Document::DTO: document content-change and metadata data transfer objects
//!
//! ## Contract
//!
//! - `ModelContentChange::DTOModelContentChange`: one text change (`range`,
//!   `text`) matching the Mountain `RPCModelContentChangeDTO` wire shape;
//!   `Range` reuses the zero-based `LanguageFeature::DTO::Range::DTORange`.
//! - `TextDocumentInfo::DTOTextDocumentInfo`: open-document metadata (`uri`,
//!   `version`, `language_id`) matching the Mountain
//!   `RPC::Workspace::TextDocumentInfo::DTOTextDocumentInfo` wire shape.
//! - `MUST` serialize the fields `camelCase`;
//!   `TextDocumentInfo::DTOTextDocumentInfo` keeps the wire's literal
//!   `language_id` key (mechanism: `#[serde(rename_all = "camelCase")]` and
//!   `#[serde(rename = ...)]`).
//!
//! ## Limits
//!
//! - Does not validate ranges, URIs or language identifiers: the document
//!   provider owns validation.
//! - Does not track document contents or changes; these are plain carriers.

/// One text change: the range to replace and the new text to insert.
///
/// `Text` may be empty for a deletion and `Range` may be empty for an
/// insertion.
#[path = "DTO/ModelContentChange.rs"]
pub mod ModelContentChange;

/// Open document metadata: URI, version and language identifier.
#[path = "DTO/TextDocumentInfo.rs"]
pub mod TextDocumentInfo;
