//! # LanguageFeature::ProvidePasteEdits: request paste edits
//!
//! ## Contract
//!
//! - `Fn(DocumentURI, RangesDTO, DataTransferDTO, ContextDTO) ->
//!   Action::Struct<...>`: create an effect that requests paste edits for a set
//!   of ranges from `Registry::Trait`, resolving to `Option<Value>`.
//! - `MUST NOT` validate the ranges, transfer or context locally; the effect
//!   forwards them to `Registry::ProvidePasteEdits`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvidePasteEdits` returns its own error through
//!   `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use crate::LanguageFeature::Registry;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will request paste edits.
pub fn Fn(
	DocumentURI:Url,

	RangesDTO:Value,

	DataTransferDTO:Value,

	ContextDTO:Value,
) -> Action::Struct<Arc<dyn Registry::Trait>, Common::Enum, Option<Value>> {
	Action::Struct::New(Arc::new(move |Registry:Arc<dyn Registry::Trait>| {
		let DocumentURIClone = DocumentURI.clone();

		let RangesDTOClone = RangesDTO.clone();

		let DataTransferDTOClone = DataTransferDTO.clone();

		let ContextDTOClone = ContextDTO.clone();

		Box::pin(async move {
			Registry
				.ProvidePasteEdits(
					DocumentURIClone,
					RangesDTOClone,
					DataTransferDTOClone,
					ContextDTOClone,
				)
				.await
		})
	}))
}
