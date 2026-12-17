//! # ProvideDocumentHighlights Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that requests document highlights at a
//! position from the `Registry::Trait` capability.
//!
//! ## What it refuses
//!
//! - Nothing locally: `ProvideDocumentHighlights` returns its own error
//!   through `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use super::{DTO::Position, Registry};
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
