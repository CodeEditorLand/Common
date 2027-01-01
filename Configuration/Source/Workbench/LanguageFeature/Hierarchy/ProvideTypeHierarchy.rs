//! # LanguageFeature::ProvideTypeHierarchy: request type-hierarchy supertypes
//!
//! ## Contract
//!
//! - `Fn(ItemDTO) -> Action::EffectActionRow<...>`: create an effect that
//!   requests the type-hierarchy supertypes of `ItemDTO` from
//!   `Registry::ContractRegistryTrait`, resolving to `Option<Value>`.
//! - `MUST NOT` inspect the item locally; the effect forwards `ItemDTO` to
//!   `Registry::ProvideTypeHierarchySupertypes`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideTypeHierarchySupertypes` returns its own error
//!   through `Common::Enum`.

/// Creates an effect that, when executed, will request type hierarchy
/// supertypes.
pub fn Fn(
	ItemDTO: Value,
) -> Action::EffectActionRow<
	Arc<dyn Registry::ContractRegistryTrait>,
	Common::ErrorCommon,
	Option<Value>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Registry: Arc<dyn Registry::ContractRegistryTrait>| {
			let ItemDTOClone = ItemDTO.clone();

			Box::pin(async move {
				Registry.ProvideTypeHierarchySupertypes(ItemDTOClone).await
			})
		},
	))
}

use std::sync::Arc;

use serde_json::Value;

use crate::{Effect::Action, Error::Common, LanguageFeature::Registry};
