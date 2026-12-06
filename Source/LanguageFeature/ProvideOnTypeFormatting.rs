//! # ProvideOnTypeFormatting Effect
//!
//! Defines the `Action::Struct` for requesting on-type formatting edits from a
//! language feature provider.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use super::{
	DTO::{Position, TextEdit},
	Registry,
};
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will request on-type formatting
/// edits.
pub fn Fn(
	DocumentURI:Url,

	Position::Struct:Position::Struct,

	Character:String,

	OptionsDTO:Value,
) -> Action::Struct<
	Arc<dyn Registry::Trait>,
	Common::Enum,
	Option<Vec<TextEdit::Struct>>,
> {
	Action::Struct::New(Arc::new(
		move |Registry:Arc<dyn Registry::Trait>| {
			let DocumentURIClone = DocumentURI.clone();

			let CharacterClone = Character.clone();

			let OptionsDTOClone = OptionsDTO.clone();

			Box::pin(async move {
				Registry
					.ProvideOnTypeFormattingEdits(
						DocumentURIClone,
						Position::Struct,
						CharacterClone,
						OptionsDTOClone,
					)
					.await
			})
		},
	))
}
