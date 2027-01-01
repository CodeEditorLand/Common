//! # SourceControlManagement::DTO::QuickDiff::QuickDiffProvider: One registered quick-diff provider

/// One registered quick-diff provider.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct QuickDiffQuickDiffProvider {
	/// The host-assigned provider handle.
	pub Handle: u32,

	/// The sidecar hosting the provider.
	pub SideCarIdentifier: String,

	/// The URI scheme the provider serves.
	pub Scheme: String,

	/// The provider's optional display label.
	pub Label: Option<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
