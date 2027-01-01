//! # Authentication::DTO::Session::AuthenticationSessionChangeEvent: The sessions added, removed and changed by one authentication event

/// The sessions added, removed and changed by one authentication event.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SessionAuthenticationSessionChangeEvent {
	/// The provider whose sessions changed.
	#[serde(rename = "providerId", alias = "providerID")]
	pub ProviderID: String,

	/// The sessions added.
	pub Added: Vec<super::AuthenticationSession::SessionAuthenticationSession>,

	/// The sessions removed.
	pub Removed:
		Vec<super::AuthenticationSession::SessionAuthenticationSession>,

	/// The sessions whose state changed.
	pub Changed:
		Vec<super::AuthenticationSession::SessionAuthenticationSession>,
}

use serde::{Deserialize, Serialize};
