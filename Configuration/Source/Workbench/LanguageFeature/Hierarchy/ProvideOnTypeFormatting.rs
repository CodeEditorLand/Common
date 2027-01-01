//! # LanguageFeature::ProvideOnTypeFormatting: request on-type formatting edits
//!
//! ## Contract
//!
//! - `Fn(DocumentURI, PositionDTO, Character, OptionsDTO) ->
//!   Action::EffectActionRow<...>`: create an effect that requests on-type
//!   formatting edits for `Character` at `PositionDTO` with `OptionsDTO` from
//!   `Registry::ContractRegistryTrait`, resolving to
//!   `Option<Vec<TextEdit::DTOTextEdit>>`.
//! - `MUST NOT` validate the character or options locally; the effect forwards
//!   them to `Registry::ProvideOnTypeFormattingEdits`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideOnTypeFormattingEdits` returns its own error
//!   through `Common::Enum`.

/// Creates an effect that, when executed, will request on-type formatting
/// edits.
pub fn Fn(
	DocumentURI: Url,

	PositionDTO: Position::DTOPosition,

	Character: String,

	OptionsDTO: Value,
) -> Action::EffectActionRow<
	Arc<dyn Registry::ContractRegistryTrait>,
	Common::ErrorCommon,
	Option<Vec<TextEdit::DTOTextEdit>>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Registry: Arc<dyn Registry::ContractRegistryTrait>| {
			let DocumentURIClone = DocumentURI.clone();

			let CharacterClone = Character.clone();

			let OptionsDTOClone = OptionsDTO.clone();

			Box::pin(async move {
				Registry
					.ProvideOnTypeFormattingEdits(
						DocumentURIClone,
						PositionDTO,
						CharacterClone,
						OptionsDTOClone,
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
	LanguageFeature::{
		DTO::{Position, TextEdit},
		Registry,
	},
};
