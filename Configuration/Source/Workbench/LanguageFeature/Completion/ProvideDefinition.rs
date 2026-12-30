//! # LanguageFeature::ProvideDefinition: request definition locations
//!
//! ## Contract
//!
//! - `Fn(DocumentURI, PositionDTO) -> Action::Struct<...>`: create an effect
//!   that requests definition locations at `PositionDTO` from
//!   `Registry::Trait`, resolving to `Option<Vec<Location::Struct>>`.
//! - `MUST NOT` inspect the document locally; the effect forwards the URI and
//!   position to `Registry::ProvideDefinition`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideDefinition` returns its own error through
//!   `Common::Enum`.

/// Creates an effect that, when executed, will request definition locations.
pub fn Fn(
	DocumentURI:Url,

	PositionDTO:Position::Struct,
) -> Action::Struct<
	Arc<dyn Registry::Trait>,

	Common::Enum,

	Option<Vec<Location::Struct>>,

> {

	Action::Struct::New(Arc::new(move |Registry:Arc<dyn Registry::Trait>| {
		let DocumentURIClone = DocumentURI.clone();

		Box::pin(async move {
			Registry.ProvideDefinition(DocumentURIClone, PositionDTO).await
		})
	}))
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
