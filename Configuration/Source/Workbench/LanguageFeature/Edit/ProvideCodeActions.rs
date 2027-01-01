//! # LanguageFeature::ProvideCodeActions: request code actions
//!
//! ## Contract
//!
//! - `Fn(DocumentURI, RangeOrSelectionDTO, ContextDTO) ->
//!   Action::EffectActionRow<...>`: create an effect that requests code actions
//!   for a document range or selection and context from
//!   `Registry::ContractRegistryTrait`, resolving to `Option<Value>`.
//! - `MUST NOT` validate the range, selection or context locally; the effect
//!   forwards them to `Registry::ProvideCodeActions`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideCodeActions` returns its own error through
//!   `Common::Enum`.

/// Creates an effect that, when executed, will request code actions.
pub fn Fn(
	DocumentURI: Url,

	RangeOrSelectionDTO: Value,

	ContextDTO: Value,
) -> Action::EffectActionRow<
	Arc<dyn Registry::ContractRegistryTrait>,
	Common::ErrorCommon,
	Option<Value>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Registry: Arc<dyn Registry::ContractRegistryTrait>| {
			let DocumentURIClone = DocumentURI.clone();

			let RangeOrSelectionDTOClone = RangeOrSelectionDTO.clone();

			let ContextDTOClone = ContextDTO.clone();

			Box::pin(async move {
				Registry
					.ProvideCodeActions(
						DocumentURIClone,
						RangeOrSelectionDTOClone,
						ContextDTOClone,
					)
					.await
			})
		},
	))
}

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use crate::{Effect::Action, Error::Common, LanguageFeature::Registry};
