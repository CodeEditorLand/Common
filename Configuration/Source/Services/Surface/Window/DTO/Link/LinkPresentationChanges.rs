//! # Window::DTO::Link::LinkPresentationChanges: LinkPresentationChanges

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LinkLinkPresentationChanges {

	/// The insertion count.
	pub Insertions:u32,

	/// The deletion count.
	pub Deletions:u32,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
