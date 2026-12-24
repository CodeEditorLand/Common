//! # LanguageFeature::ProvideSignatureHelp: request signature help
//!
//! ## Contract
//!
//! - `Fn(DocumentURI, PositionDTO, ContextDTO) -> Action::Struct<...>`: create
//!   an effect that requests signature help at `PositionDTO` with `ContextDTO`
//!   from `Registry::Trait`, resolving to `Option<Value>`.
//! - `MUST NOT` validate the position or context locally; the effect forwards
//!   them to `Registry::ProvideSignatureHelp`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideSignatureHelp` returns its own error through
//!   `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use crate::LanguageFeature::{DTO::Position, Registry};
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will request signature help.
pub fn Fn(
	DocumentURI:Url,

	PositionDTO:Position::Struct,

	ContextDTO:Value,
) -> Action::Struct<Arc<dyn Registry::Trait>, Common::Enum, Option<Value>> {
	Action::Struct::New(Arc::new(move |Registry:Arc<dyn Registry::Trait>| {
		let DocumentURIClone = DocumentURI.clone();

		let ContextDTOClone = ContextDTO.clone();

		Box::pin(async move {
			Registry
				.ProvideSignatureHelp(
					DocumentURIClone,
					PositionDTO,
					ContextDTOClone,
				)
				.await
		})
	}))
}
