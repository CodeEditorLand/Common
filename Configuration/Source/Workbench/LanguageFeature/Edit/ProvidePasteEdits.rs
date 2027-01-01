//! # LanguageFeature::ProvidePasteEdits: request paste edits
//!
//! ## Contract
//!
//! - `Fn(DocumentURI, RangesDTO, DataTransferDTO, ContextDTO) ->
//!   Action::EffectActionRow<...>`: create an effect that requests paste edits
//!   for a set of ranges from `Registry::ContractRegistryTrait`, resolving to
//!   `Option<Value>`.
//! - `MUST NOT` validate the ranges, transfer or context locally; the effect
//!   forwards them to `Registry::ProvidePasteEdits`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvidePasteEdits` returns its own error through
//!   `Common::Enum`.

/// Creates an effect that, when executed, will request paste edits.
pub fn Fn(
	DocumentURI: Url,

	RangesDTO: Value,

	DataTransferDTO: Value,

	ContextDTO: Value,
) -> Action::EffectActionRow<
	Arc<dyn Registry::ContractRegistryTrait>,
	Common::ErrorCommon,
	Option<Value>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Registry: Arc<dyn Registry::ContractRegistryTrait>| {
			let DocumentURIClone = DocumentURI.clone();

			let RangesDTOClone = RangesDTO.clone();

			let DataTransferDTOClone = DataTransferDTO.clone();

			let ContextDTOClone = ContextDTO.clone();

			Box::pin(async move {
				Registry
					.ProvidePasteEdits(
						DocumentURIClone,
						RangesDTOClone,
						DataTransferDTOClone,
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
