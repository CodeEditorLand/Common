//! # Document::DTO::TextDocumentInfo: Open document metadata: URI, version and language identifier

/// Open document metadata: URI, version and language identifier.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DTOTextDocumentInfo {
	/// Document URI.
	#[serde(rename = "uri", alias = "uRI")]
	pub URI: String,

	/// Document version number.
	pub Version: i32,

	/// Language identifier of the document.
	#[serde(rename = "language_id", alias = "languageID")]
	pub LanguageID: String,
}

use serde::{Deserialize, Serialize};

use crate::LanguageFeature::DTO::Range::DTORange as RangeDTO;
