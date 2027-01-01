//! # LanguageFeature::PrepareDocumentPaste: prepare a paste operation
//!
//! ## Contract
//!
//! - `Fn(DocumentURI, RangesDTO, DataTransferDTO) ->
//!   Action::EffectActionRow<...>`: create an effect that asks
//!   `Registry::ContractRegistryTrait` to prepare a paste edit operation,
//!   resolving to `Option<Value>`.
//! - `MUST NOT` validate the ranges or transfer locally; the effect forwards
//!   them to `Registry::PrepareDocumentPaste`.
//!
//! ## Limits
//!
//! - Nothing locally: `PrepareDocumentPaste` returns its own error through
//!   `Common::Enum`.

/// Creates an effect that, when executed, will prepare a paste operation.
pub fn Fn(
	DocumentURI: Url,

	RangesDTO: Value,

	DataTransferDTO: Value,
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

			Box::pin(async move {
				Registry
					.PrepareDocumentPaste(
						DocumentURIClone,
						RangesDTOClone,
						DataTransferDTOClone,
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
