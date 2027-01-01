//! # LanguageFeature::RegisterProvider: register a language feature provider
//!
//! ## Contract
//!
//! - `Fn(ProviderType, SelectorDTO, SideCarIdentifier, ExtensionIdentifierDTO,
//!   OptionsDTO) -> Action::EffectActionRow<...>`: create an effect that
//!   registers a provider of `ProviderType` hosted by `SideCarIdentifier` and
//!   contributed by `ExtensionIdentifierDTO`, resolving to its `u32` handle.
//! - `MUST NOT` allocate the handle locally; `Registry::RegisterProvider`
//!   returns it (mechanism: `Result<u32, Common::Enum>`).
//!
//! ## Limits
//!
//! - Nothing locally: `Registry.RegisterProvider` returns its own error through
//!   `Common::Enum`.

/// Creates an effect that, when executed, will register a new language feature
/// provider with the host's central registry.
/// It uses the `LanguageFeatureProviderRegistry` capability from the
/// environment.
///
/// # Parameters
/// * `ProviderType`: The enum variant identifying the feature type.
/// * `SelectorDTO`: The document selector that determines when this provider is
///   active.
/// * `SideCarIdentifier`: The ID of the sidecar hosting the provider logic.
/// * `ExtensionIdentifierDTO`: The ID of the extension contributing the
///   provider.
/// * `OptionsDTO`: Optional, feature-specific options.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves with a unique `u32` handle for
/// the registration.
pub fn Fn(
	ProviderTypeValue: ProviderType::DTOProviderType,

	SelectorDTO: Value,

	SideCarIdentifier: String,

	ExtensionIdentifierDTO: Value,

	OptionsDTO: Option<Value /* ProviderOptionsDTO */>,
) -> Action::EffectActionRow<
	Arc<dyn Registry::ContractRegistryTrait>,
	Common::ErrorCommon,
	u32,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Registry: Arc<dyn Registry::ContractRegistryTrait>| {
			let SelectorClone = SelectorDTO.clone();

			let SideCarIdentifierClone = SideCarIdentifier.clone();

			let ExtensionIdentifierClone = ExtensionIdentifierDTO.clone();

			let OptionsClone = OptionsDTO.clone();

			Box::pin(async move {
				Registry
					.RegisterProvider(
						SideCarIdentifierClone,
						ProviderTypeValue,
						SelectorClone,
						ExtensionIdentifierClone,
						OptionsClone,
					)
					.await
			})
		},
	))
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	Effect::Action,
	Error::Common,
	LanguageFeature::{DTO::ProviderType, Registry},
};
