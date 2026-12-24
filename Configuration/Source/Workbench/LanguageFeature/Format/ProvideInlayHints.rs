//! # LanguageFeature::ProvideInlayHints: request inlay hints
//!
//! ## Contract
//!
//! - `Fn(DocumentURI, RangeDTO) -> Action::Struct<...>`: create an effect that
//!   requests inlay hints for `DocumentURI` over `RangeDTO` from
//!   `Registry::Trait`, resolving to `Option<Value>`.
//! - `MUST NOT` compute hints locally; the effect forwards the URI and range to
//!   `Registry::ProvideInlayHints`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideInlayHints` returns its own error through
//!   `Common::Enum`.

/// Creates an effect that, when executed, will request inlay hints.
pub fn Fn(
	DocumentURI:Url,

	RangeDTO:Value,
) -> Action::Struct<Arc<dyn Registry::Trait>, Common::Enum, Option<Value>> {
	Action::Struct::New(Arc::new(move |Registry:Arc<dyn Registry::Trait>| {
		let DocumentURIClone = DocumentURI.clone();

		let RangeDTOClone = RangeDTO.clone();

		Box::pin(async move {
			Registry.ProvideInlayHints(DocumentURIClone, RangeDTOClone).await
		})
	}))
}

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use crate::LanguageFeature::{DTO::Range, Registry};
use crate::{Effect::Action, Error::Common};
