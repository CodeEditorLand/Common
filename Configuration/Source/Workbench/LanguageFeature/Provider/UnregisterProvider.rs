//! # LanguageFeature::UnregisterProvider: unregister a provider
//!
//! ## Contract
//!
//! - `Fn(Handle) -> Action::EffectActionRow<...>`: create an effect that
//!   unregisters the provider registered under `Handle`, resolving to `()`.
//! - `MUST` forward `Handle` unchanged to `Registry::UnregisterProvider`.
//!
//! ## Limits
//!
//! - Nothing locally: `Registry.UnregisterProvider` returns its own error
//!   through `Common::Enum` for an unknown handle.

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
/// An `Action::EffectActionRow` that resolves to `()` on success.
pub fn Fn(
	Handle: u32,
) -> Action::EffectActionRow<
	Arc<dyn Registry::ContractRegistryTrait>,
	Common::ErrorCommon,
	(),
> {
	Action::EffectActionRow::New(Arc::new(
		move |Registry: Arc<dyn Registry::ContractRegistryTrait>| {
			Box::pin(async move { Registry.UnregisterProvider(Handle).await })
		},
	))
}

use std::sync::Arc;

use crate::{Effect::Action, Error::Common, LanguageFeature::Registry};
