//! # Authentication::DTO::Session::AuthenticationSessionOptions: Options for requesting a session

/// Options for requesting a session.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SessionAuthenticationSessionOptions {
	/// Whether to create a session when none exists.
	pub CreateIfNone: Option<bool>,

	/// Whether to force a new session.
	pub ForceNewSession: Option<bool>,

	/// Whether to return silently without prompting.
	pub Silent: Option<bool>,

	/// Whether to clear the stored session preference.
	pub ClearSessionPreference: Option<bool>,
}

use serde::{Deserialize, Serialize};
