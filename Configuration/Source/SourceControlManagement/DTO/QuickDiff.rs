//! # SourceControlManagement::DTO::QuickDiff: quick-diff provider shapes
//!
//! ## Contract
//!
//! - `QuickDiffProvider`: the descriptor of one registered quick-diff provider
//!   (`Handle`, `SideCarIdentifier`, `Scheme`, optional `Label`), fields
//!   serialised `camelCase`.
//! - `QuickDiffState`: one quick-diff result (`ModifiedURI`, optional
//!   `OriginalURI`, opaque `Changes`), fields serialised `camelCase`.
//! - `MUST` keep `Changes` as opaque values because each edit kind has its own
//!   shape (mechanism: `Vec<Value>` field).
//!
//! ## Limits
//!
//! - Does not compute the diff or read the original resource: the provider
//!   implementation owns both.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One registered quick-diff provider.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct QuickDiffProvider {
	/// The host-assigned provider handle.
	pub Handle:u32,

	/// The sidecar hosting the provider.
	pub SideCarIdentifier:String,

	/// The URI scheme the provider serves.
	pub Scheme:String,

	/// The provider's optional display label.
	pub Label:Option<String>,
}

/// One quick-diff result.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct QuickDiffState {
	/// The URI of the modified resource.
	pub ModifiedURI:String,

	/// The URI of the original resource, when one exists.
	pub OriginalURI:Option<String>,

	/// The opaque changes between the original and the modified resource.
	pub Changes:Vec<Value>,
}
