//! # LanguageFeature::ProvideSignatureHelp: request signature help
//!
//! ## Contract
//!
//! - `Fn(DocumentURI, PositionDTO, ContextDTO) ->
//!   Action::EffectActionRow<...>`: create an effect that requests signature
//!   help at `PositionDTO` with `ContextDTO` from
//!   `Registry::ContractRegistryTrait`, resolving to `Option<Value>`.
//! - `MUST NOT` validate the position or context locally; the effect forwards
//!   them to `Registry::ProvideSignatureHelp`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideSignatureHelp` returns its own error through
//!   `Common::Enum`.

/// Creates an effect that, when executed, will request signature help.
pub fn Fn(
	DocumentURI: Url,

	PositionDTO: Position::DTOPosition,

	ContextDTO: Value,
) -> Action::EffectActionRow<
	Arc<dyn Registry::ContractRegistryTrait>,
	Common::ErrorCommon,
	Option<Value>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Registry: Arc<dyn Registry::ContractRegistryTrait>| {
			let DocumentURIClone = DocumentURI.clone();

			let ContextDTOClone = ContextDTO.clone();

			Box::pin(async move {
				Registry
					.ProvideSignatureHelp(
						DocumentURIClone,
						PositionDTO,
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

use crate::{
	Effect::Action,
	Error::Common,
	LanguageFeature::{DTO::Position, Registry},
};
