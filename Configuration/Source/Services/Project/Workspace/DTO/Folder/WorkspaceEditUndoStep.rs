//! # Workspace::DTO::Folder::WorkspaceEditUndoStep: One step of `workspace.applyEditSequence`

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;
use crate::Utility::URLSerializationHelper;

/// One step of `workspace.applyEditSequence`.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The edit applied by this step.
	pub Edit:Value,

	/// Undo-stop metadata for this step.
	pub Metadata:Option<Value>,
}
