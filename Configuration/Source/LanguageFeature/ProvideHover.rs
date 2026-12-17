//! # ProvideHover Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that requests hover information at a document
//! position from the `Registry::Trait` capability, resolving to
//! `Option<HoverResult::Struct>`.
//!
//! ## What it refuses
//!
//! - Nothing locally: `ProvideHover` returns its own error through
//!   `Common::Enum`.

use std::sync::Arc;

use url::Url;

use super::{
	DTO::{HoverResult, Position},
	Registry,
};
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will request hover information for a
/// symbol at a given position in a document.
/// It uses the `LanguageFeatureProviderRegistry` capability from the
/// environment to find and invoke the appropriate hover provider.
///
/// # Parameters
/// * `DocumentURI`: The `Url` of the document in which the hover was requested.
/// * `PositionDTO`: The line and column `PositionDTO` where the hover was
///   requested.
///
/// # Returns
/// An `Action::Struct` that resolves with an `Option<HoverResultDTO>`,
/// containing the hover content if a provider was found and returned a result,
/// or `None` otherwise.
pub fn Fn(
	DocumentURI:Url,

	PositionDTO:Position::Struct,
) -> Action::Struct<
	Arc<dyn Registry::Trait>,
	Common::Enum,
	Option<HoverResult::Struct>,
> {
	Action::Struct::New(Arc::new(move |Registry:Arc<dyn Registry::Trait>| {
		let URIClone = DocumentURI.clone();

		Box::pin(
			async move { Registry.ProvideHover(URIClone, PositionDTO).await },
		)
	}))
}
