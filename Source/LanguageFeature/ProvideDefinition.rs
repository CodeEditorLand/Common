//! # ProvideDefinition Effect
//!
//! Defines the `Action::Struct` for requesting definition locations from a
//! language feature provider.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use url::Url;

use super::{
	DTO::{Location, Position},
	Registry,
};
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will request definition locations.
pub fn Fn(
	DocumentURI:Url,

	Position::Struct:Position::Struct,
) -> Action::Struct<
	Arc<dyn Registry::Trait>,
	Common::Enum,
	Option<Vec<Location::Struct>>,
> {
	Action::Struct::New(Arc::new(
		move |Registry:Arc<dyn Registry::Trait>| {
			let DocumentURIClone = DocumentURI.clone();

			Box::pin(async move {
				Registry.ProvideDefinition(DocumentURIClone, Position::Struct).await
			})
		},
	))
}
