//! # Workspace::DTO::Folder::WorkspaceFolder: One workspace folder in typed form

/// One workspace folder in typed form.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FolderWorkspaceFolder {

	/// The folder's URI.
	#[serde(rename = "uri", alias = "uRI", with = "URLSerializationHelper")]
	pub URI:Url,

	/// The folder's display name.
	pub Name:String,

	/// The folder's zero-based index in the workspace.
	pub Index:usize,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
