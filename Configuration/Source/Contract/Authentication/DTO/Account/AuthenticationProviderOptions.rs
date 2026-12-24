//! # Authentication::DTO::Account::AuthenticationProviderOptions: Options a provider declares at registration time

use serde::{Deserialize, Serialize};

/// Options a provider declares at registration time.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// Whether the provider supports multiple accounts.
	pub SupportsMultipleAccounts:bool,
}
