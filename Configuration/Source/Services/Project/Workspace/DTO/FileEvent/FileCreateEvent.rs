//! # Workspace::DTO::FileEvent::FileCreateEvent: The files a create event applies to

/// The files a create event applies to.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FileEventFileCreateEvent {

	/// The URIs of the files that are being or were created.
	pub Files:Vec<String>,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
