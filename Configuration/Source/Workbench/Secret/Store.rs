//! # Secret::Store: write a secret
//!
//! ## Contract
//!
//! - `Fn(ExtensionIdentifier, Key, Value) -> Action::EffectActionRow<...>`:
//!   create an effect that stores `Value` under `Key` in
//!   `ExtensionIdentifier`'s namespace through `Provider::SecretProviderTrait`,
//!   resolving to `()`.
//! - `MUST` carry the extension namespace, the key and the value: the host
//!   decides where the secret lives (mechanism: all three are required
//!   parameters).
//!
//! ## Limits
//!
//! - Nothing locally: `Provider::StoreSecret` returns its own error through
//!   `Common::Enum`.
//! - Does not guarantee a plaintext fallback or any storage format: the
//!   provider owns the backend.

/// Creates an effect that, when executed, will store a secret in the host's
/// secure storage (e.g., OS keychain).
///
/// # Parameters
/// * `ExtensionIdentifier`: The ID of the extension that owns the secret.
/// * `Key`: The key to store the secret under.
/// * `Value`: The secret string to be stored.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves to `()` on success.
pub fn Fn(
	ExtensionIdentifier: String,

	Key: String,

	Value: String,
) -> Action::EffectActionRow<
	Arc<dyn Provider::SecretProviderTrait>,
	Common::ErrorCommon,
	(),
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Provider::SecretProviderTrait>| {
			let ExtensionIdentifierClone = ExtensionIdentifier.clone();

			let KeyClone = Key.clone();

			let ValueClone = Value.clone();

			Box::pin(async move {
				Capability
					.StoreSecret(ExtensionIdentifierClone, KeyClone, ValueClone)
					.await
			})
		},
	))
}

use std::sync::Arc;

use super::Provider;
use crate::{Effect::Action, Error::Common};
