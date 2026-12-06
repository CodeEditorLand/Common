//! # ProvideInlayHints Effect
//!
//! Defines the `Action::Struct` for requesting inlay hints from a language
//! feature provider.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use super::{
	DTO::Range,
	Registry,
};
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will request inlay hints.
pub fn Fn(
	DocumentURI:Url,

	RangeDTO:Value,
) -> Action::Struct<
	Arc<dyn Registry::Trait>,
	Common::Enum,
	Option<Value>,
> {
	Action::Struct::New(Arc::new(
		move |Registry:Arc<dyn Registry::Trait>| {
			let DocumentURIClone = DocumentURI.clone();

			let RangeDTOClone = RangeDTO.clone();

			Box::pin(async move {
				Registry
					.ProvideInlayHints(DocumentURIClone, RangeDTOClone)
					.await
			})
		},
	))
}
