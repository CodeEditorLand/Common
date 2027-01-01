//! # LanguageFeature::ProvideInlineEdits: request inline edits
//!
//! ## Contract
//!
//! - `Fn(DocumentURI, RangeDTO, ContextDTO) -> Action::EffectActionRow<...>`:
//!   create an effect that requests inline edits for a document range and
//!   context from `Registry::ContractRegistryTrait`, resolving to
//!   `Option<Value>`.
//! - `MUST NOT` validate the range or context locally; the effect forwards them
//!   to `Registry::ProvideInlineEdits`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideInlineEdits` returns its own error through
//!   `Common::Enum`.

/// Creates an effect that, when executed, will request inline edits.
pub fn Fn(
	DocumentURI: Url,

	RangeDTO: Value,

	ContextDTO: Value,
) -> Action::EffectActionRow<
	Arc<dyn Registry::ContractRegistryTrait>,
	Common::ErrorCommon,
	Option<Value>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Registry: Arc<dyn Registry::ContractRegistryTrait>| {
			let DocumentURIClone = DocumentURI.clone();

			let RangeDTOClone = RangeDTO.clone();

			let ContextDTOClone = ContextDTO.clone();

			Box::pin(async move {
				Registry
					.ProvideInlineEdits(
						DocumentURIClone,
						RangeDTOClone,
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
