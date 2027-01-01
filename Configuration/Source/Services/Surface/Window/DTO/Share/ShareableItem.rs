//! # Window::DTO::Share::ShareableItem: One item that can be shared

/// One item that can be shared.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ShareShareableItem {

	/// The URI of the resource to share.
	#[serde(rename = "resourceUri", alias = "resourceURI")]
	pub ResourceURI:String,

	/// The optional selection within the resource.
	pub Selection:Option<Value>,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
