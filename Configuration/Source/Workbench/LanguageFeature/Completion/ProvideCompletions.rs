//! # LanguageFeature::ProvideCompletions: request completion items
//!
//! ## Contract
//!
//! - `Fn(DocumentURI, PositionDTO, ContextDTO, CancellationTokenValue) ->
//!   Action::EffectActionRow<...>`: create an effect that requests completions
//!   at `PositionDTO` with `ContextDTO` and an optional cancellation token from
//!   `Registry::ContractRegistryTrait`, resolving to
//!   `Option<CompletionList::DTOCompletionList>`.
//! - `MUST NOT` filter or validate completions locally; the effect forwards
//!   every argument to `Registry::ProvideCompletions`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideCompletions` returns its own error through
//!   `Common::Enum`.

/// Creates an effect that, when executed, will request code completion items
/// for a given position in a document.
pub fn Fn(
	DocumentURI: Url,

	PositionDTO: Position::DTOPosition,

	ContextDTO: CompletionContext::DTOCompletionContext,

	CancellationTokenValue: Option<Value>,
) -> Action::EffectActionRow<
	Arc<dyn Registry::ContractRegistryTrait>,
	Common::ErrorCommon,
	Option<CompletionList::DTOCompletionList>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Registry: Arc<dyn Registry::ContractRegistryTrait>| {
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
		},
	))
}

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use crate::{
	Effect::Action,
	Error::Common,
	LanguageFeature::{
		DTO::{CompletionContext, CompletionList, Position},
		Registry,
	},
};
