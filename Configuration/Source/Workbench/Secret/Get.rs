//! # Secret::Get: read a secret
//!
//! ## Contract
//!
//! - `Fn(ExtensionIdentifier, Key) -> Action::EffectActionRow<...>`: create an
//!   effect that reads the secret stored under `Key` in `ExtensionIdentifier`'s
//!   namespace through `Provider::SecretProviderTrait`, resolving to
//!   `Option<String>`.
//! - `MUST` name the namespace: every lookup carries `ExtensionIdentifier`
//!   (mechanism: the parameter is required by `Fn`).
//! - `MUST` forward the result unchanged: a missing secret arrives as
//!   `Ok(None)` (mechanism: `Result<Option<String>, Common::Enum>`).
//!
//! ## Limits
//!
//! - Nothing locally: `Provider::GetSecret` returns its own error through
//!   `Common::Enum`.
//! - Does not decide whether a `None` means the key is absent or unreadable
//!   beyond what the provider reports.

/// Creates an effect that, when executed, will retrieve a secret from the
/// host's secure storage (e.g., OS keychain).
///
/// # Parameters
/// * `ExtensionIdentifier`: The ID of the extension that owns the secret.
/// * `Key`: The key of the secret to retrieve.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves with an `Option<String>`,
/// containing the secret's value or `None` if the secret does not exist.
pub fn Fn(
	ExtensionIdentifier: String,

	Key: String,
) -> Action::EffectActionRow<
	Arc<dyn Provider::SecretProviderTrait>,
	Common::ErrorCommon,
	Option<String>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Provider::SecretProviderTrait>| {
			let ExtensionIdentifierClone = ExtensionIdentifier.clone();

			let KeyClone = Key.clone();

			Box::pin(async move {
				Capability.GetSecret(ExtensionIdentifierClone, KeyClone).await
			})
		},
	))
}

use std::sync::Arc;

use super::Provider;
use crate::{Effect::Action, Error::Common};
