//! # ProvideCodeActions Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that requests code actions for a document
//! range/selection and context from the `Registry::Trait` capability.
//!
//! ## What it refuses
//!
//! - Nothing locally: `ProvideCodeActions` returns its own error through
//!   `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use super::Registry;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will request code actions.
pub fn Fn(
	DocumentURI:Url,

	RangeOrSelectionDTO:Value,

	ContextDTO:Value,
) -> Action::Struct<Arc<dyn Registry::Trait>, Common::Enum, Option<Value>> {
	Action::Struct::New(Arc::new(move |Registry:Arc<dyn Registry::Trait>| {
		let DocumentURIClone = DocumentURI.clone();

		let RangeOrSelectionDTOClone = RangeOrSelectionDTO.clone();

		let ContextDTOClone = ContextDTO.clone();

		Box::pin(async move {
			Registry
				.ProvideCodeActions(
					DocumentURIClone,
					RangeOrSelectionDTOClone,
					ContextDTOClone,
				)
				.await
		})
	}))
}
