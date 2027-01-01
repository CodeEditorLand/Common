//! # Workspace::DTO::FileEvent::FileRenamePair: One old/new URI pair of a rename event

/// One old/new URI pair of a rename event.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FileEventFileRenamePair {

	/// The URI before the rename.
	#[serde(rename = "oldUri", alias = "oldURI")]
	pub OldURI:String,

	/// The URI after the rename.
	#[serde(rename = "newUri", alias = "newURI")]
	pub NewURI:String,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
