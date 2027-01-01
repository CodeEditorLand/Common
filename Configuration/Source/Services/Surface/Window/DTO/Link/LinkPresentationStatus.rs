//! # Window::DTO::Link::LinkPresentationStatus: One link-presentation status

/// One link-presentation status.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LinkLinkPresentationStatus {

	/// The semantic status kind.
	pub Kind:String,

	/// The status label.
	pub Label:String,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
