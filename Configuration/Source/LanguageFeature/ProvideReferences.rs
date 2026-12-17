//! # ProvideReferences Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that requests reference locations for a
//! position and context from the `Registry::Trait` capability, resolving to
//! `Option<Vec<Location::Struct>>`.
//!
//! ## What it refuses
//!
//! - Nothing locally: `ProvideReferences` returns its own error through
//!   `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use super::{
	DTO::{Location, Position},
	Registry,
};
use crate::{Effect::Action, Error::Common};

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
