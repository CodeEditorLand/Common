//! # LanguageFeature::ProvideRenameEdits: request rename edits
//!
//! ## Contract
//!
//! - `Fn(DocumentURI, PositionDTO, NewName) -> Action::Struct<...>`: create an
//!   effect that requests rename edits at `PositionDTO` to `NewName` from
//!   `Registry::Trait`, resolving to `Option<Value>`.
//! - `MUST NOT` validate `NewName` locally; the effect forwards it to
//!   `Registry::ProvideRenameEdits`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideRenameEdits` returns its own error through
//!   `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use crate::LanguageFeature::{DTO::Position, Registry};
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will request rename edits.
pub fn Fn(
	DocumentURI:Url,

	PositionDTO:Position::Struct,

	NewName:String,
) -> Action::Struct<Arc<dyn Registry::Trait>, Common::Enum, Option<Value>> {
	Action::Struct::New(Arc::new(move |Registry:Arc<dyn Registry::Trait>| {
		let DocumentURIClone = DocumentURI.clone();

		let NewNameClone = NewName.clone();

		Box::pin(async move {
			Registry
				.ProvideRenameEdits(DocumentURIClone, PositionDTO, NewNameClone)
				.await
		})
	}))
}
