//! # LanguageFeature::ProvideLinkedEditingRanges: request linked editing ranges
//!
//! ## Contract
//!
//! - `Fn(DocumentURI, PositionDTO) -> Action::Struct<...>`: create an effect
//!   that requests linked editing ranges at `PositionDTO` from
//!   `Registry::Trait`, resolving to `Option<Value>`.
//! - `MUST NOT` inspect the document locally; the effect forwards the URI and
//!   position to `Registry::ProvideLinkedEditingRanges`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideLinkedEditingRanges` returns its own error
//!   through `Common::Enum`.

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

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use crate::LanguageFeature::{DTO::Position, Registry};
use crate::{Effect::Action, Error::Common};
