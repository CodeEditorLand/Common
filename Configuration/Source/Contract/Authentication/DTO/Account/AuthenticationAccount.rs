//! # Authentication::DTO::Account::AuthenticationAccount: One authenticated account

/// One authenticated account.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AccountAuthenticationAccount {
	/// The account's stable identifier.
	#[serde(rename = "id", alias = "iD")]
	pub ID: String,

	/// The account's display label.
	pub Label: String,
}

use serde::{Deserialize, Serialize};
