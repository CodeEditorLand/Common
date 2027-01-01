//! # DTO: a batch of changes across the workspace
//!
//! ## Contract
//!
//! - `Struct { Edits: Vec<(Value, Vec<Value>)> }`: a serializable workspace
//!   edit holding text edits grouped by resource URI.
//! - `MUST` serialize and deserialize with the `camelCase` field name `edits`
//!   (mechanism: `#[serde(rename_all = "camelCase")]`).
//!
//! ## Limits
//!
//! - Does not validate URIs or edit shapes: the elements are untyped
//!   `serde_json::Value`s and the applier owns validation.

/// A batch of changes applied across multiple files in the workspace.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeDTO {

	/// A list of text edits to apply, grouped by resource URI.
	/// The structure is `[ [uri_dto, [text_edit_dto, ...]], ... ]`
	pub Edits:Vec<(Value, Vec<Value>)>,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
