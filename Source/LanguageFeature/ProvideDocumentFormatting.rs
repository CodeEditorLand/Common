//! # ProvideDocumentFormatting Effect
//!
//! Defines the `Action::Struct` for requesting document formatting edits from a
//! language feature provider.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use super::{
	DTO::TextEdit::Struct,
	Registry,
};
use crate::{
	Effect::Action,
	Error::Common,
};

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
	Action::Struct::New(Arc::new(
		move |Registry:Arc<dyn Registry::Trait>| {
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
		},
	))
}
