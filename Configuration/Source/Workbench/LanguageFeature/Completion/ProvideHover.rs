//! # LanguageFeature::ProvideHover: request hover information
//!
//! ## Contract
//!
//! - `Fn(DocumentURI, PositionDTO) -> Action::EffectActionRow<...>`: create an
//!   effect that requests hover information at `PositionDTO` from
//!   `Registry::ContractRegistryTrait`, resolving to
//!   `Option<HoverResult::DTOHoverResult>`.
//! - `MUST NOT` inspect the document locally; the effect forwards the URI and
//!   position to `Registry::ProvideHover`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideHover` returns its own error through
//!   `Common::Enum`.

/// Creates an effect that, when executed, will request hover information for a
/// symbol at a given position in a document.
///
/// It uses the `LanguageFeatureProviderRegistry` capability from the
/// environment to find and invoke the appropriate hover provider.
pub fn Fn(
	DocumentURI: Url,

	PositionDTO: Position::DTOPosition,
) -> Action::EffectActionRow<
	Arc<dyn Registry::ContractRegistryTrait>,
	Common::ErrorCommon,
	Option<HoverResult::DTOHoverResult>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Registry: Arc<dyn Registry::ContractRegistryTrait>| {
			let URIClone = DocumentURI.clone();

			Box::pin(async move {
				Registry.ProvideHover(URIClone, PositionDTO).await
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
		DTO::{HoverResult, Position},
		Registry,
	},
};
