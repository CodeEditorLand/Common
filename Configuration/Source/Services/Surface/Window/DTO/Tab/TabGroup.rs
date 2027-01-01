//! # Window::DTO::Tab::TabGroup: One tab group

/// One tab group.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TabTabGroup {
	/// Whether this group is the active group.
	pub IsActive: bool,

	/// The view column the group occupies.
	pub ViewColumn: u32,

	/// The tabs in this group, in display order.
	pub Tabs: Vec<super::Tab::TabTab>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;
