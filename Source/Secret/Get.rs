//! # Secret::Get: read a secret
//!
//! ## What this is
//!
//! An `Action::Struct` that, when executed, retrieves a secret from the host's
//! secure storage (e.g., the OS keychain).
//!
//! ## Why it exists
//!
//! A caller names the extension and the key; the host holds the keychain. One
//! effect is the seam, so no extension can read another's secret.
//!
//! ## What it refuses
//!
//! - A missing namespace: every lookup carries `ExtensionIdentifier`.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use super::Provider;
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will retrieve a secret from the
/// host's secure storage (e.g., OS keychain).
///
/// # Parameters
/// * `ExtensionIdentifier`: The ID of the extension that owns the secret.
/// * `Key`: The key of the secret to retrieve.
///
/// # Returns
/// An `Action::Struct` that resolves with an `Option<String>`, containing the
/// secret's value or `None` if the secret does not exist.
pub fn Fn(
	ExtensionIdentifier:String,

	Key:String,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, Option<String>> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
		let ExtensionIdentifierClone = ExtensionIdentifier.clone();

		let KeyClone = Key.clone();

		Box::pin(async move {
			Capability
				.GetSecret(ExtensionIdentifierClone, KeyClone)
				.await
		})
	}))
}
