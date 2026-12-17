//! # ProvideOnTypeFormatting Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that requests on-type formatting edits for a
//! document position, character and options from the `Registry::Trait`
//! capability, resolving to `Option<Vec<TextEdit::Struct>>`.
//!
//! ## What it refuses
//!
//! - Nothing locally: `ProvideOnTypeFormattingEdits` returns its own error
//!   through `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use super::{
	DTO::{Position, TextEdit},
	Registry,
};
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will request on-type formatting
/// edits.
pub fn Fn(
	DocumentURI:Url,

	PositionDTO:Position::Struct,

	Character:String,

	OptionsDTO:Value,
) -> Action::Struct<
	Arc<dyn Registry::Trait>,
	Common::Enum,
	Option<Vec<TextEdit::Struct>>,
> {
	Action::Struct::New(Arc::new(move |Registry:Arc<dyn Registry::Trait>| {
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
	}))
}
