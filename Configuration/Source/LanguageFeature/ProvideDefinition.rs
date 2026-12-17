//! # ProvideDefinition Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that requests definition locations at a
//! position from the `Registry::Trait` capability, resolving to
//! `Option<Vec<Location::Struct>>`.
//!
//! ## What it refuses
//!
//! - Nothing locally: `ProvideDefinition` returns its own error through
//!   `Common::Enum`.

use std::sync::Arc;

use url::Url;

use super::{
	DTO::{Location, Position},
	Registry,
};
use crate::{Effect::Action, Error::Common};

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
