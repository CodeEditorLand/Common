//! # LanguageFeature::ProvideDocumentFormatting: request document formatting edits
//!
//! ## Contract
//!
//! - `Fn(DocumentURI, OptionsDTO) -> Action::Struct<...>`: create an effect
//!   that requests formatting edits for `DocumentURI` with `OptionsDTO` from
//!   `Registry::Trait`, resolving to `Option<Vec<TextEdit::Struct>>`.
//! - `MUST NOT` validate formatting options locally; the effect forwards them
//!   to `Registry::ProvideDocumentFormattingEdits`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideDocumentFormattingEdits` returns its own error
//!   through `Common::Enum`.

/// Creates an effect that, when executed, will request document formatting
/// edits.
pub fn Fn(
	DocumentURI:Url,

	OptionsDTO:Value,
) -> Action::Struct<
	Arc<dyn Registry::Trait>,

	Common::Enum,

	Option<Vec<TextEdit::Struct>>,

> {

	Action::Struct::New(Arc::new(move |Registry:Arc<dyn Registry::Trait>| {
		let DocumentURIClone = DocumentURI.clone();

		let OptionsDTOClone = OptionsDTO.clone();

		Box::pin(async move {
			Registry
				.ProvideDocumentFormattingEdits(
					DocumentURIClone,

					OptionsDTOClone,
				)
				.await
		})
	}))
}

use std::sync::Arc;

use serde_json::Value;

use url::Url;

use crate::{
	Effect::Action,
	Error::Common,
	LanguageFeature::{DTO::TextEdit, Registry},
};
