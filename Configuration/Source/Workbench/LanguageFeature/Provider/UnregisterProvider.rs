//! # LanguageFeature::UnregisterProvider: unregister a provider
//!
//! ## Contract
//!
//! - `Fn(Handle) -> Action::Struct<...>`: create an effect that unregisters the
//!   provider registered under `Handle`, resolving to `()`.
//! - `MUST` forward `Handle` unchanged to `Registry::UnregisterProvider`.
//!
//! ## Limits
//!
//! - Nothing locally: `Registry.UnregisterProvider` returns its own error
//!   through `Common::Enum` for an unknown handle.

use std::sync::Arc;

use crate::LanguageFeature::Registry;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will unregister a language feature
/// provider from the host's central registry using its unique handle.
/// It uses the `LanguageFeatureProviderRegistry` capability from the
/// environment.
///
/// # Parameters
/// * `Handle`: The `u32` handle that was returned when the provider was
///   registered.
///
/// # Returns
/// An `Action::Struct` that resolves to `()` on success.
pub fn Fn(
	Handle:u32,
) -> Action::Struct<Arc<dyn Registry::Trait>, Common::Enum, ()> {
	Action::Struct::New(Arc::new(move |Registry:Arc<dyn Registry::Trait>| {
		Box::pin(async move { Registry.UnregisterProvider(Handle).await })
	}))
}
