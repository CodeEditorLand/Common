//! # ProvideSelectionRanges Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that requests selection ranges for a document
//! URI and a list of positions from the `Registry::Trait` capability.
//!
//! ## What it refuses
//!
//! - Nothing locally: `ProvideSelectionRanges` returns its own error through
//!   `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use super::{DTO::Position, Registry};
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will request selection ranges.
pub fn Fn(
	DocumentURI:Url,

	Positions:Vec<Position::Struct>,
) -> Action::Struct<Arc<dyn Registry::Trait>, Common::Enum, Option<Value>> {
	Action::Struct::New(Arc::new(move |Registry:Arc<dyn Registry::Trait>| {
		let DocumentURIClone = DocumentURI.clone();

		let PositionsClone = Positions.clone();

		Box::pin(async move {
			Registry
				.ProvideSelectionRanges(DocumentURIClone, PositionsClone)
				.await
		})
	}))
}
