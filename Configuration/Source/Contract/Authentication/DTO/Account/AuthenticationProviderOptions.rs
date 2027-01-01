//! # Authentication::DTO::Account::AuthenticationProviderOptions: Options a provider declares at registration time

/// Options a provider declares at registration time.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AccountAuthenticationProviderOptions {

	/// Whether the provider supports multiple accounts.
	pub SupportsMultipleAccounts:bool,
}

use serde::{Deserialize, Serialize};
