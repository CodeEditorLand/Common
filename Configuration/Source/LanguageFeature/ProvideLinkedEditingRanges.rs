//! # ProvideLinkedEditingRanges Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that requests linked editing ranges at a
//! position from the `Registry::Trait` capability.
//!
//! ## What it refuses
//!
//! - Nothing locally: `ProvideLinkedEditingRanges` returns its own error
//!   through `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use super::{DTO::Position, Registry};
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will request linked editing ranges.
pub fn Fn(
	DocumentURI:Url,

	PositionDTO:Position::Struct,
) -> Action::Struct<Arc<dyn Registry::Trait>, Common::Enum, Option<Value>> {
	Action::Struct::New(Arc::new(move |Registry:Arc<dyn Registry::Trait>| {
		let DocumentURIClone = DocumentURI.clone();

		Box::pin(async move {
			Registry
				.ProvideLinkedEditingRanges(DocumentURIClone, PositionDTO)
				.await
		})
	}))
}
