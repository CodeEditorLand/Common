//! # Workspace::DTO::Folder::WorkspaceEditUndoStep: One step of `workspace.applyEditSequence`

/// One step of `workspace.applyEditSequence`.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FolderWorkspaceEditUndoStep {

	/// The edit applied by this step.
	pub Edit:Value,

	/// Undo-stop metadata for this step.
	pub Metadata:Option<Value>,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
