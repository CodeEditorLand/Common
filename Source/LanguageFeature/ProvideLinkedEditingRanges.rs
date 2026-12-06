//! # ProvideLinkedEditingRanges Effect
//!
//! Defines the `Action::Struct` for requesting linked editing ranges from a
//! language feature provider.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use super::{
	DTO::Position::Struct,
	Registry,
};
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will request linked editing ranges.
pub fn Fn(
	DocumentURI:Url,

	Position::Struct:Position::Struct,
) -> Action::Struct<
	Arc<dyn Registry::Trait>,
	Common::Enum,
	Option<Value>,
> {
	Action::Struct::New(Arc::new(
		move |Registry:Arc<dyn Registry::Trait>| {
			let DocumentURIClone = DocumentURI.clone();

			Box::pin(async move {
				Registry
					.ProvideLinkedEditingRanges(DocumentURIClone, Position::Struct)
					.await
			})
		},
	))
}
