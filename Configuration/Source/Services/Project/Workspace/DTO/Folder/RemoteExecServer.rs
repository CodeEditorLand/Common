//! # Workspace::DTO::Folder::RemoteExecServer: The descriptor returned by `workspace.getRemoteExecServer`

/// The descriptor returned by `workspace.getRemoteExecServer`.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FolderRemoteExecServer {
	/// The remote authority the server belongs to.
	pub Authority: String,

	/// Whether an exec server is available for the authority.
	pub Available: bool,

	/// The opaque environment descriptor, when available.
	pub Environment: Option<Value>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;
