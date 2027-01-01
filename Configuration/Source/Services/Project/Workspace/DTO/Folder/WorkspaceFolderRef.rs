//! # Workspace::DTO::Folder::WorkspaceFolderRef: The RPC workspace-folder wire shape (`uri`, `name`)

/// The RPC workspace-folder wire shape (`uri`, `name`).
///
/// Distinct from the typed `WorkspaceFolder::FolderWorkspaceFolder` (`URI` as `URL` plus
/// `Index`); this matches the provider-side
/// `RPC::Workspace::WorkspaceFolder::FolderWorkspaceFolder::Struct`.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FolderWorkspaceFolderRef {

	/// Folder URI string.
	#[serde(rename = "uri", alias = "uRI")]
	pub URI:String,

	/// Folder display name.
	pub Name:String,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
