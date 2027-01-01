//! # LanguageFeature::ProvideDocumentOnDropEdits: request drop edits
//!
//! ## Contract
//!
//! - `Fn(DocumentURI, PositionDTO, DataTransferDTO) ->
//!   Action::EffectActionRow<...>`: create an effect that requests
//!   drag-and-drop edits from `Registry::ContractRegistryTrait`, resolving to
//!   `Option<Value>`.
//! - `MUST NOT` validate the position or transfer locally; the effect forwards
//!   them to `Registry::ProvideDocumentOnDropEdits`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideDocumentOnDropEdits` returns its own error
//!   through `Common::Enum`.

/// Creates an effect that, when executed, will request drop edits.
pub fn Fn(
	DocumentURI: Url,

	PositionDTO: Position::DTOPosition,

	DataTransferDTO: Value,
) -> Action::EffectActionRow<
	Arc<dyn Registry::ContractRegistryTrait>,
	Common::ErrorCommon,
	Option<Value>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Registry: Arc<dyn Registry::ContractRegistryTrait>| {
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
		},
	))
}

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use crate::{
	Effect::Action,
	Error::Common,
	LanguageFeature::{DTO::Position, Registry},
};
