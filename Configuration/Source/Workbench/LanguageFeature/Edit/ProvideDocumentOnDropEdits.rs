//! # LanguageFeature::ProvideDocumentOnDropEdits: request drop edits
//!
//! ## Contract
//!
//! - `Fn(DocumentURI, PositionDTO, DataTransferDTO) -> Action::Struct<...>`:
//!   create an effect that requests drag-and-drop edits from `Registry::Trait`,
//!   resolving to `Option<Value>`.
//! - `MUST NOT` validate the position or transfer locally; the effect forwards
//!   them to `Registry::ProvideDocumentOnDropEdits`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideDocumentOnDropEdits` returns its own error
//!   through `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use crate::LanguageFeature::{DTO::Position, Registry};
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will request drop edits.
pub fn Fn(
	DocumentURI:Url,

	PositionDTO:Position::Struct,

	DataTransferDTO:Value,
) -> Action::Struct<Arc<dyn Registry::Trait>, Common::Enum, Option<Value>> {
	Action::Struct::New(Arc::new(move |Registry:Arc<dyn Registry::Trait>| {
		let DocumentURIClone = DocumentURI.clone();

		let DataTransferDTOClone = DataTransferDTO.clone();

		Box::pin(async move {
			Registry
				.ProvideDocumentOnDropEdits(
					DocumentURIClone,
					PositionDTO,
					DataTransferDTOClone,
				)
				.await
		})
	}))
}
