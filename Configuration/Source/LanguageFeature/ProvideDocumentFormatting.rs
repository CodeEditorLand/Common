//! # ProvideDocumentFormatting Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that requests document formatting edits for a
//! document URI and options from the `Registry::Trait` capability, resolving
//! to `Option<Vec<TextEdit::Struct>>`.
//!
//! ## What it refuses
//!
//! - Nothing locally: `ProvideDocumentFormattingEdits` returns its own error
//!   through `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use super::{DTO::TextEdit, Registry};
use crate::{Effect::Action, Error::Common};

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
