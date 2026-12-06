//! # ProvideCompletions Effect
//!
//! Defines the `Action::Struct` for requesting completion items at a specific
//! document position.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use super::{
	DTO::{
		CompletionContext,
		CompletionList,
		Position,
	},
	Registry,
};
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will request code completion items
/// for a given position in a document.
pub fn Fn(
	DocumentURI:Url,

	Position::Struct:Position::Struct,

	ContextDTO:CompletionContext::Struct,

	CancellationTokenValue:Option<Value>,
) -> Action::Struct<
	Arc<dyn Registry::Trait>,
	Common::Enum,
	Option<CompletionList::Struct>,
> {
	Action::Struct::New(Arc::new(
		move |Registry:Arc<dyn Registry::Trait>| {
			let URIClone = DocumentURI.clone();

			// PositionDTO is Copy
			let PositionClone = Position::Struct;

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
		},
	))
}
