//! # LanguageFeature::ProvideMappedEdits: request mapped edits
//!
//! ## Contract
//!
//! - `Fn(DocumentURI, CodeBlocks, ContextDTO) -> Action::Struct<...>`: create
//!   an effect that requests mapped edits for code blocks from
//!   `Registry::Trait`, resolving to `Option<Value>`.
//! - `MUST NOT` validate the code blocks or context locally; the effect
//!   forwards them to `Registry::ProvideMappedEdits`.
//!
//! ## Limits
//!
//! - Nothing locally: `ProvideMappedEdits` returns its own error through
//!   `Common::Enum`.

/// Creates an effect that, when executed, will request mapped edits.
pub fn Fn(
	DocumentURI:Url,

	CodeBlocks:Vec<String>,

	ContextDTO:Value,
) -> Action::Struct<Arc<dyn Registry::Trait>, Common::Enum, Option<Value>> {
	Action::Struct::New(Arc::new(move |Registry:Arc<dyn Registry::Trait>| {
		let DocumentURIClone = DocumentURI.clone();

		let CodeBlocksClone = CodeBlocks.clone();

		let ContextDTOClone = ContextDTO.clone();

		Box::pin(async move {
			Registry
				.ProvideMappedEdits(
					DocumentURIClone,
					CodeBlocksClone,
					ContextDTOClone,
				)
				.await
		})
	}))
}

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use crate::LanguageFeature::Registry;
use crate::{Effect::Action, Error::Common};
