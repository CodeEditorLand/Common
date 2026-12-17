//! # ProvideCompletions Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that requests completion items for a document
//! position, context and optional cancellation token from the `Registry::Trait`
//! capability, resolving to `Option<CompletionList::Struct>`.
//!
//! ## What it refuses
//!
//! - Nothing locally: `ProvideCompletions` returns its own error through
//!   `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use super::{
	DTO::{CompletionContext, CompletionList, Position},
	Registry,
};
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will request code completion items
/// for a given position in a document.
pub fn Fn(
	DocumentURI:Url,

	PositionDTO:Position::Struct,

	ContextDTO:CompletionContext::Struct,

	CancellationTokenValue:Option<Value>,
) -> Action::Struct<
	Arc<dyn Registry::Trait>,
	Common::Enum,
	Option<CompletionList::Struct>,
> {
	Action::Struct::New(Arc::new(move |Registry:Arc<dyn Registry::Trait>| {
		let URIClone = DocumentURI.clone();

		// PositionDTO is Copy
		let PositionClone = PositionDTO;

		let ContextClone = ContextDTO.clone();

		let TokenClone = CancellationTokenValue.clone();

		Box::pin(async move {
			Registry
				.ProvideCompletions(
					URIClone,
					PositionClone,
					ContextClone,
					TokenClone,
				)
				.await
		})
	}))
}
