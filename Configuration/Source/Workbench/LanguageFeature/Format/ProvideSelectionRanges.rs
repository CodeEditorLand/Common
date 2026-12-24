//! # LanguageFeature::ProvideSelectionRanges: request selection ranges
//!
//! ## Contract
//!
//! - `Fn(DocumentURI, Positions) -> Action::Struct<...>`: create an effect that
//!   requests selection ranges for `Positions` in `DocumentURI` from
//!   `Registry::Trait`, resolving to `Option<Value>`.
//! - `MUST NOT` compute ranges locally; the effect forwards the URI and
//!   positions to `Registry::ProvideSelectionRanges`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideSelectionRanges` returns its own error through
//!   `Common::Enum`.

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

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use crate::LanguageFeature::{DTO::Position, Registry};
use crate::{Effect::Action, Error::Common};
