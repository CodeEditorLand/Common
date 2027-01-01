//! # LanguageFeature::ProvideDefinition: request definition locations
//!
//! ## Contract
//!
//! - `Fn(DocumentURI, PositionDTO) -> Action::EffectActionRow<...>`: create an
//!   effect that requests definition locations at `PositionDTO` from
//!   `Registry::ContractRegistryTrait`, resolving to
//!   `Option<Vec<Location::DTOLocation>>`.
//! - `MUST NOT` inspect the document locally; the effect forwards the URI and
//!   position to `Registry::ProvideDefinition`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideDefinition` returns its own error through
//!   `Common::Enum`.

/// Creates an effect that, when executed, will request definition locations.
pub fn Fn(
	DocumentURI: Url,

	PositionDTO: Position::DTOPosition,
) -> Action::EffectActionRow<
	Arc<dyn Registry::ContractRegistryTrait>,
	Common::ErrorCommon,
	Option<Vec<Location::DTOLocation>>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Registry: Arc<dyn Registry::ContractRegistryTrait>| {
			let DocumentURIClone = DocumentURI.clone();

			Box::pin(async move {
				Registry.ProvideDefinition(DocumentURIClone, PositionDTO).await
			})
		},
	))
}

use std::sync::Arc;

use url::Url;

use crate::{
	Effect::Action,
	Error::Common,
	LanguageFeature::{
		DTO::{Location, Position},
		Registry,
	},
};
