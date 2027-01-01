//! # Authentication::DTO::Session::AuthenticationSession: One authentication session

/// One authentication session.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SessionAuthenticationSession {

	/// The session's identifier.
	#[serde(rename = "id", alias = "iD")]
	pub ID:String,

	/// The session's access token.
	pub AccessToken:String,

	/// The account the session belongs to.
	pub Account:super::super::Account::AuthenticationAccount::AccountAuthenticationAccount,

	/// The scopes the session granted.
	pub Scopes:Vec<String>,
}

use serde::{Deserialize, Serialize};
