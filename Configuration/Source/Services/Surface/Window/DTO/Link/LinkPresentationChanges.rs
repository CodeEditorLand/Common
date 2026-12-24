//! # Window::DTO::Link::LinkPresentationChanges: LinkPresentationChanges

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;
use crate::Utility::URLSerializationHelper;

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The insertion count.
	pub Insertions:u32,

	/// The deletion count.
	pub Deletions:u32,
}
