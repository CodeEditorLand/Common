//! # Secret::Delete: remove a secret
//!
//! ## What this is
//!
//! An `Action::Struct` that, when executed, deletes a secret from the host's
//! secure storage (e.g., the OS keychain).
//!
//! ## Why it exists
//!
//! An extension that is removed must take its credentials with it. One effect
//! removes the entry by its namespace and key.
//!
//! ## What it refuses
//!
//! - A wildcard delete: the extension and key are both required.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use super::Provider;
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will delete a secret from the host's
/// secure storage (e.g., OS keychain).
///
/// # Parameters
/// * `ExtensionIdentifier`: The ID of the extension that owns the secret.
/// * `Key`: The key of the secret to delete.
///
/// # Returns
/// An `Action::Struct` that resolves to `()` on success.
pub fn Fn(
	ExtensionIdentifier:String,

	Key:String,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, ()> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
		let ExtensionIdentifierClone = ExtensionIdentifier.clone();

		let KeyClone = Key.clone();

		Box::pin(async move {
			Capability
				.DeleteSecret(ExtensionIdentifierClone, KeyClone)
				.await
		})
	}))
}
