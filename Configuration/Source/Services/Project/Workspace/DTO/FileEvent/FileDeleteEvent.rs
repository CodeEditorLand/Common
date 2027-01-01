//! # Workspace::DTO::FileEvent::FileDeleteEvent: The files a delete event applies to

/// The files a delete event applies to.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FileEventFileDeleteEvent {

	/// The URIs of the files that are being or were deleted.
	pub Files:Vec<String>,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
