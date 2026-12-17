//! # HoverResultDTO
//!
//! ## What this is
//!
//! The serializable hover result, analogous to `vscode.Hover`: one or more
//! markdown contents and an optional range (defaulting to the word at the
//! request position).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the hover
//!   provider owns result construction.

use serde::{Deserialize, Serialize};

use super::{MarkdownString, Range};

/// A serializable struct that represents the content to be displayed in a
/// hover tooltip, analogous to `vscode.Hover`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The contents of the hover, which can be one or more markdown strings.
	pub Contents:Vec<MarkdownString::Struct>,

	/// An optional range to which this hover applies. When not specified, the
	/// range of the word at the request position is used.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Range:Option<Range::Struct>,
}
