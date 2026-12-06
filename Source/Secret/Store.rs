//! # Secret::Store: write a secret
//!
//! ## What this is
//!
//! An `Action::Struct` that, when executed, stores a secret in the host's secure
//! storage (e.g., the OS keychain).
//!
//! ## Why it exists
//!
//! Writing a credential is a host operation. One effect carries the extension
//! namespace, the key and the value, and the host decides where it lives.
//!
//! ## What it refuses
//!
//! - A plaintext fallback: the contract names secure storage only.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use super::Provider;
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will store a secret in the host's
/// secure storage (e.g., OS keychain).
///
/// # Parameters
/// * `ExtensionIdentifier`: The ID of the extension that owns the secret.
/// * `Key`: The key to store the secret under.
/// * `Value`: The secret string to be stored.
///
/// # Returns
/// An `Action::Struct` that resolves to `()` on success.
pub fn Fn(
	ExtensionIdentifier:String,

	Key:String,

	Value:String,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, ()> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
		let ExtensionIdentifierClone = ExtensionIdentifier.clone();

		let KeyClone = Key.clone();

		let ValueClone = Value.clone();

		Box::pin(async move {
			Capability
				.StoreSecret(ExtensionIdentifierClone, KeyClone, ValueClone)
				.await
		})
	}))
}
