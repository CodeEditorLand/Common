//! # LanguageFeature::ProvideDocumentHighlights: request document highlights
//!
//! ## Contract
//!
//! - `Fn(DocumentURI, PositionDTO) -> Action::EffectActionRow<...>`: create an
//!   effect that requests document highlights at `PositionDTO` from
//!   `Registry::ContractRegistryTrait`, resolving to `Option<Value>`.
//! - `MUST NOT` inspect the document locally; the effect forwards the URI and
//!   position to `Registry::ProvideDocumentHighlights`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideDocumentHighlights` returns its own error through
//!   `Common::Enum`.

/// Creates an effect that, when executed, will request document highlights.
pub fn Fn(
	DocumentURI: Url,

	PositionDTO: Position::DTOPosition,
) -> Action::EffectActionRow<
	Arc<dyn Registry::ContractRegistryTrait>,
	Common::ErrorCommon,
	Option<Value>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Registry: Arc<dyn Registry::ContractRegistryTrait>| {
			let DocumentURIClone = DocumentURI.clone();

			Box::pin(async move {
				Registry
					.ProvideDocumentHighlights(DocumentURIClone, PositionDTO)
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
	LanguageFeature::{DTO::Position, Registry},
};
