//! # Secret::Delete: remove a secret
//!
//! ## Contract
//!
//! - `Fn(ExtensionIdentifier, Key) -> Action::EffectActionRow<...>`: create an
//!   effect that deletes the secret stored under `Key` in
//!   `ExtensionIdentifier`'s namespace through `Provider::SecretProviderTrait`,
//!   resolving to `()`.
//! - `MUST` name both the extension and the key: no wildcard delete exists
//!   (mechanism: both are required `String` parameters).
//!
//! ## Limits
//!
//! - Nothing locally: `Provider::DeleteSecret` returns its own error through
//!   `Common::Enum`.
//! - Does not report whether the key existed: `DeleteSecret` resolves to `()`
//!   either way (mechanism: return type).

/// Creates an effect that, when executed, will delete a secret from the host's
/// secure storage (e.g., OS keychain).
///
/// # Parameters
/// * `ExtensionIdentifier`: The ID of the extension that owns the secret.
/// * `Key`: The key of the secret to delete.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves to `()` on success.
pub fn Fn(
	ExtensionIdentifier: String,

	Key: String,
) -> Action::EffectActionRow<
	Arc<dyn Provider::SecretProviderTrait>,
	Common::ErrorCommon,
	(),
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Provider::SecretProviderTrait>| {
			let ExtensionIdentifierClone = ExtensionIdentifier.clone();

			let KeyClone = Key.clone();

			Box::pin(async move {
				Capability
					.DeleteSecret(ExtensionIdentifierClone, KeyClone)
					.await
			})
		},
	))
}

use std::sync::Arc;

use super::Provider;
use crate::{Effect::Action, Error::Common};
