//! # Authentication::DTO: authentication session data transfer objects
//!
//! ## Contract
//!
//! - `AuthenticationSession`, `AuthenticationAccount`,
//!   `AuthenticationProviderOptions` and `AuthenticationSessionOptions`:
//!   serializable shapes for the `authentication` namespace, fields
//!   serialised `camelCase`.
//! - `AuthenticationSessionChangeEvent`: the added, removed and changed
//!   sessions of one `authentication.onDidChangeSessions` notification.
//! - `MUST` keep `Scopes` as the scope strings the provider granted
//!   (mechanism: `Vec<String>` field).
//! - `MUST` keep `AccessToken` out of any display or log surface: the DTO is
//!   a wire carrier, never a presentation shape (mechanism: field
//!   documentation and consumer obligation).
//!
//! ## Limits
//!
//! - Does not validate scopes or tokens: the provider owns their meaning.
//! - Does not model the `AuthenticationProvider` callbacks
//!   (`getSessions`, `createSession`, `removeSession`); the extension host
//!   invokes them through the reverse bridge.

use serde::{Deserialize, Serialize};

/// One authenticated account.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AuthenticationAccount {
	/// The account's stable identifier.
	pub ID:String,

	/// The account's display label.
	pub Label:String,
}

/// One authentication session.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AuthenticationSession {
	/// The session's identifier.
	pub ID:String,

	/// The session's access token.
	pub AccessToken:String,

	/// The account the session belongs to.
	pub Account:AuthenticationAccount,

	/// The scopes the session granted.
	pub Scopes:Vec<String>,
}

/// Options a provider declares at registration time.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AuthenticationProviderOptions {
	/// Whether the provider supports multiple accounts.
	pub SupportsMultipleAccounts:bool,
}

/// Options for requesting a session.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AuthenticationSessionOptions {
	/// Whether to create a session when none exists.
	pub CreateIfNone:Option<bool>,

	/// Whether to force a new session.
	pub ForceNewSession:Option<bool>,

	/// Whether to return silently without prompting.
	pub Silent:Option<bool>,

	/// Whether to clear the stored session preference.
	pub ClearSessionPreference:Option<bool>,
}

/// The sessions added, removed and changed by one authentication event.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AuthenticationSessionChangeEvent {
	/// The provider whose sessions changed.
	pub ProviderID:String,

	/// The sessions added.
	pub Added:Vec<AuthenticationSession>,

	/// The sessions removed.
	pub Removed:Vec<AuthenticationSession>,

	/// The sessions whose state changed.
	pub Changed:Vec<AuthenticationSession>,
}
