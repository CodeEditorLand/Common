//! # LanguageFeature::ProvideReferences: request reference locations
//!
//! ## Contract
//!
//! - `Fn(DocumentURI, PositionDTO, ContextDTO) -> Action::Struct<...>`: create
//!   an effect that requests reference locations at `PositionDTO` with
//!   `ContextDTO` from `Registry::Trait`, resolving to
//!   `Option<Vec<Location::Struct>>`.
//! - `MUST NOT` inspect the document locally; the effect forwards every
//!   argument to `Registry::ProvideReferences`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideReferences` returns its own error through
//!   `Common::Enum`.

/// Creates an effect that, when executed, will request reference locations.
pub fn Fn(
	DocumentURI:Url,

	PositionDTO:Position::Struct,

	ContextDTO:Value,
) -> Action::Struct<
	Arc<dyn Registry::Trait>,

	Common::Enum,

	Option<Vec<Location::Struct>>,

> {

	Action::Struct::New(Arc::new(move |Registry:Arc<dyn Registry::Trait>| {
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
	}))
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
