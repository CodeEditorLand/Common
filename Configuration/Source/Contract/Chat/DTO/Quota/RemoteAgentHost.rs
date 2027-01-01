//! # Chat::DTO::Quota::RemoteAgentHost: One remote agent host

/// One remote agent host.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct QuotaRemoteAgentHost {
	/// The host's display name.
	pub Name: String,

	/// The host's address (`host:port`, `ws://` or `wss://`).
	pub Address: String,

	/// The connection token the host requires, when any.
	pub ConnectionToken: Option<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
