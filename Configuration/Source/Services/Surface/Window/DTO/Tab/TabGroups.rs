//! # Window::DTO::Tab::TabGroups: The complete tab and tab-group state

/// The complete tab and tab-group state.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TabTabGroups {

	/// Every tab group, in display order.
	pub All:Vec<super::TabGroup::TabTabGroup>,

	/// The active tab group.
	pub ActiveTabGroup:super::TabGroup::TabTabGroup,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
