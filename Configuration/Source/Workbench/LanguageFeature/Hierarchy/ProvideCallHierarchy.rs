//! # LanguageFeature::ProvideCallHierarchy: request call-hierarchy incoming calls
//!
//! ## Contract
//!
//! - `Fn(ItemDTO) -> Action::EffectActionRow<...>`: create an effect that
//!   requests incoming calls for `ItemDTO` from
//!   `Registry::ContractRegistryTrait`, resolving to `Option<Value>`.
//! - `MUST NOT` validate `ItemDTO` locally; the effect forwards it to
//!   `Registry::ProvideCallHierarchyIncomingCalls`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideCallHierarchyIncomingCalls` returns its own error
//!   through `Common::Enum`.

/// Creates an effect that, when executed, will request call hierarchy incoming
/// calls.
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
				Registry.ProvideCallHierarchyIncomingCalls(ItemDTOClone).await
			})
		},
	))
}

use std::sync::Arc;

use serde_json::Value;

use crate::{Effect::Action, Error::Common, LanguageFeature::Registry};
