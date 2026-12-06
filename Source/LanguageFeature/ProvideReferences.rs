//! # ProvideReferences Effect
//!
//! Defines the `Action::Struct` for requesting reference locations from a
//! language feature provider.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use super::{
	DTO::{Location, Position},
	Registry,
};
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will request reference locations.
pub fn Fn(
	DocumentURI:Url,

	Position::Struct:Position::Struct,

	ContextDTO:Value,
) -> Action::Struct<
	Arc<dyn Registry::Trait>,
	Common::Enum,
	Option<Vec<Location::Struct>>,
> {
	Action::Struct::New(Arc::new(
		move |Registry:Arc<dyn Registry::Trait>| {
			let DocumentURIClone = DocumentURI.clone();

			let ContextDTOClone = ContextDTO.clone();

			Box::pin(async move {
				Registry
					.ProvideReferences(
						DocumentURIClone,
						Position::Struct,
						ContextDTOClone,
					)
					.await
			})
		},
	))
}
