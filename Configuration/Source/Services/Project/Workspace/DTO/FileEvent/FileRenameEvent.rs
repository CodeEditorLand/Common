//! # Workspace::DTO::FileEvent::FileRenameEvent: The files a rename event applies to

/// The files a rename event applies to.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FileEventFileRenameEvent {

	/// The old/new URI pairs that are being or were renamed.
	pub Files:Vec<super::FileRenamePair::FileEventFileRenamePair>,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
