//! # Window::DTO::Tab::TabGroups: The complete tab and tab-group state

/// The complete tab and tab-group state.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// Every tab group, in display order.
	pub All:Vec<super::TabGroup::Struct>,

	/// The active tab group.
	pub ActiveTabGroup:super::TabGroup::Struct,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
