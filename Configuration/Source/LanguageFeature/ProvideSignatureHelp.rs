//! # ProvideSignatureHelp Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that requests signature help for a position
//! and context from the `Registry::Trait` capability.
//!
//! ## What it refuses
//!
//! - Nothing locally: `ProvideSignatureHelp` returns its own error through
//!   `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use super::{DTO::Position, Registry};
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
