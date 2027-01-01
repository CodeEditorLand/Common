//! # Window::DTO::Share::ProfileContentHandler: One profile-content handler's metadata

/// One profile-content handler's metadata.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ShareProfileContentHandler {

	/// The handler's identifier.
	#[serde(rename = "id", alias = "iD")]
	pub ID:String,

	/// The handler's display name.
	pub Name:String,

	/// The handler's optional description.
	pub Description:Option<String>,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
