//! # ProvideRenameEdits Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that requests rename edits for a position and
//! new name from the `Registry::Trait` capability.
//!
//! ## What it refuses
//!
//! - Nothing locally: `ProvideRenameEdits` returns its own error through
//!   `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use super::{DTO::Position, Registry};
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
