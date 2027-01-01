//! # LanguageFeature::ProvideRenameEdits: request rename edits
//!
//! ## Contract
//!
//! - `Fn(DocumentURI, PositionDTO, NewName) -> Action::EffectActionRow<...>`:
//!   create an effect that requests rename edits at `PositionDTO` to `NewName`
//!   from `Registry::ContractRegistryTrait`, resolving to `Option<Value>`.
//! - `MUST NOT` validate `NewName` locally; the effect forwards it to
//!   `Registry::ProvideRenameEdits`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideRenameEdits` returns its own error through
//!   `Common::Enum`.

/// Creates an effect that, when executed, will request rename edits.
pub fn Fn(
	DocumentURI: Url,

	PositionDTO: Position::DTOPosition,

	NewName: String,
) -> Action::EffectActionRow<
	Arc<dyn Registry::ContractRegistryTrait>,
	Common::ErrorCommon,
	Option<Value>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Registry: Arc<dyn Registry::ContractRegistryTrait>| {
			let DocumentURIClone = DocumentURI.clone();

			let NewNameClone = NewName.clone();

			Box::pin(async move {
				Registry
					.ProvideRenameEdits(
						DocumentURIClone,
						PositionDTO,
						NewNameClone,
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
