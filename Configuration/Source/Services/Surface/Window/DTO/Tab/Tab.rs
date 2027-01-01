//! # Window::DTO::Tab::Tab: One editor tab

/// One editor tab.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TabTab {
	/// The tab's display label.
	pub Label: String,

	/// Whether this tab is the active tab of its group.
	pub IsActive: bool,

	/// Whether the tab's input is dirty.
	pub IsDirty: bool,

	/// Whether the tab is pinned.
	pub IsPinned: bool,

	/// Whether the tab is in preview mode.
	pub IsPreview: bool,

	/// Whether the tab's group is the active group.
	pub IsGroupActive: bool,

	/// The tab-input discriminant.
	pub InputKind: super::TabInputKind::TabTabInputKind,

	/// The opaque input payload for `InputKind`.
	pub Input: Value,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;
