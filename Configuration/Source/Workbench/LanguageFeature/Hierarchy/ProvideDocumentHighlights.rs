//! # LanguageFeature::ProvideDocumentHighlights: request document highlights
//!
//! ## Contract
//!
//! - `Fn(DocumentURI, PositionDTO) -> Action::Struct<...>`: create an effect
//!   that requests document highlights at `PositionDTO` from `Registry::Trait`,
//!   resolving to `Option<Value>`.
//! - `MUST NOT` inspect the document locally; the effect forwards the URI and
//!   position to `Registry::ProvideDocumentHighlights`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideDocumentHighlights` returns its own error through
//!   `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use crate::LanguageFeature::{DTO::Position, Registry};
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will request document highlights.
pub fn Fn(
	DocumentURI:Url,

	PositionDTO:Position::Struct,
) -> Action::Struct<Arc<dyn Registry::Trait>, Common::Enum, Option<Value>> {
	Action::Struct::New(Arc::new(move |Registry:Arc<dyn Registry::Trait>| {
		let DocumentURIClone = DocumentURI.clone();

		Box::pin(async move {
			Registry
				.ProvideDocumentHighlights(DocumentURIClone, PositionDTO)
				.await
		})
	}))
}
