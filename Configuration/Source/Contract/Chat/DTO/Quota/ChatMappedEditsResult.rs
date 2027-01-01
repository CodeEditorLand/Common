//! # Chat::DTO::Quota::ChatMappedEditsResult: The result of one mapped-edits request

/// The result of one mapped-edits request.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct QuotaChatMappedEditsResult {

	/// An error message when the mapping failed.
	pub ErrorMessage:Option<String>,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
