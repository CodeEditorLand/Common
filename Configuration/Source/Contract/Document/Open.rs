//! # Document::Open: open or create a document
//!
//! ## Contract
//!
//! - `Fn(URIComponentsDTO: Value, LanguageIdentifier: Option<String>, Content:
//!   Option<String>) -> Action::EffectActionRow<Arc<dyn
//!   Provider::DocumentProviderTrait>, Common::Enum, URL>`: builds an effect
//!   that calls `Provider::DocumentProviderTrait::OpenDocument` with all three
//!   arguments.
//! - `MUST` return the canonical `URL` of the opened document (mechanism:
//!   return type `URL` from `Provider::DocumentProviderTrait::OpenDocument`).
//!
//! ## Limits
//!
//! - Does not parse `URIComponentsDTO`, name an untitled document or validate
//!   `LanguageIdentifier`/`Content`; `Provider::DocumentProviderTrait` owns
//!   them.
//! - Propagates `Common::Enum` from `OpenDocument` unchanged.

/// Creates an effect that, when executed, will open an existing document from a
/// URI or create a new untitled document, potentially with initial content.
///
/// # Parameters
///
/// * `URIComponentsDTO`: A `serde_json::Value` DTO representing the URI of the
///   document to open, or `null` for a new untitled document.
/// * `LanguageIdentifier`: An optional language ID, primarily for new untitled
///   documents.
/// * `Content`: Optional initial content for a new untitled document.
///
/// # Returns
///
/// An `Action::EffectActionRow` that resolves with the canonical `URL` of the
/// opened document. The effect propagates `Common::Enum` from `OpenDocument`.
pub fn Fn(
	URIComponentsDTO: Value,

	LanguageIdentifier: Option<String>,

	Content: Option<String>,
) -> Action::EffectActionRow<
	Arc<dyn Provider::DocumentProviderTrait>,
	Common::ErrorCommon,
	Url,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Provider::DocumentProviderTrait>| {
			let URIDTOClone = URIComponentsDTO.clone();

			let LanguageIdentifierClone = LanguageIdentifier.clone();

			let ContentClone = Content.clone();

			Box::pin(async move {
				Capability
					.OpenDocument(
						URIDTOClone,
						LanguageIdentifierClone,
						ContentClone,
					)
					.await
			})
		},
	))
}

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use super::Provider;
use crate::{Effect::Action, Error::Common};
