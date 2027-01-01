//! # Workspace::DTO::Folder::WorkspaceFoldersChangeEvent: The folders added and removed by one workspace-folder change

/// The folders added and removed by one workspace-folder change.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FolderWorkspaceFoldersChangeEvent {

	/// The folders added to the workspace.
	pub Added:Vec<super::WorkspaceFolder::FolderWorkspaceFolder>,

	/// The folders removed from the workspace.
	pub Removed:Vec<super::WorkspaceFolder::FolderWorkspaceFolder>,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
