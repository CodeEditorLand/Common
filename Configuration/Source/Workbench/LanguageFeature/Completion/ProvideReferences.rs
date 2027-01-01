//! # LanguageFeature::ProvideReferences: request reference locations
//!
//! ## Contract
//!
//! - `Fn(DocumentURI, PositionDTO, ContextDTO) ->
//!   Action::EffectActionRow<...>`: create an effect that requests reference
//!   locations at `PositionDTO` with `ContextDTO` from
//!   `Registry::ContractRegistryTrait`, resolving to
//!   `Option<Vec<Location::DTOLocation>>`.
//! - `MUST NOT` inspect the document locally; the effect forwards every
//!   argument to `Registry::ProvideReferences`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideReferences` returns its own error through
//!   `Common::Enum`.

/// Creates an effect that, when executed, will request reference locations.
pub fn Fn(
	DocumentURI: Url,

	PositionDTO: Position::DTOPosition,

	ContextDTO: Value,
) -> Action::EffectActionRow<
	Arc<dyn Registry::ContractRegistryTrait>,
	Common::ErrorCommon,
	Option<Vec<Location::DTOLocation>>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Registry: Arc<dyn Registry::ContractRegistryTrait>| {
			let DocumentURIClone = DocumentURI.clone();

			let ContextDTOClone = ContextDTO.clone();

			Box::pin(async move {
				Registry
					.ProvideReferences(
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
	LanguageFeature::{
		DTO::{Location, Position},
		Registry,
	},
};
