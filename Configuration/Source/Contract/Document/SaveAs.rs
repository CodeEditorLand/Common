//! # Document::SaveAs: save a document elsewhere
//!
//! ## Contract
//!
//! - `Fn(OriginalURI: URL, NewTargetURI: Option<URL>) ->
//!   Action::EffectActionRow< Arc<dyn Provider::DocumentProviderTrait>,
//!   Common::Enum, Option<URL>>`: builds an effect that calls
//!   `Provider::DocumentProviderTrait::SaveDocumentAs(OriginalURI,
//!   NewTargetURI)`.
//! - `MUST` forward `NewTargetURI` unchanged: `None` asks the provider to
//!   prompt rather than guessing a target (mechanism: `Option<URL>` parameter).
//!
//! ## Limits
//!
//! - Does not display the prompt itself or guarantee a target is chosen:
//!   `Provider::DocumentProviderTrait` owns the prompt and a cancelled save
//!   returns `None`.
//! - Propagates `Common::Enum` from `SaveDocumentAs` unchanged.

/// Creates an effect that, when executed, will save a document to a new
/// location.
///
/// # Parameters
/// * `OriginalURI`: The `URL` of the document to save.
/// * `NewTargetURI`: An optional `URL` for the new save location. If `None`, a
///   save dialog should be shown to the user.
///
/// # Returns
/// An `Action::EffectActionRow` that resolves with an `Option<URL>`, containing
/// the final `URL` of the saved file or `None` if the operation was cancelled.
/// The effect propagates `Common::Enum` from `SaveDocumentAs`.
pub fn Fn(
	OriginalURI: Url,

	NewTargetURI: Option<Url>,
) -> Action::EffectActionRow<
	Arc<dyn Provider::DocumentProviderTrait>,
	Common::ErrorCommon,
	Option<Url>,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Provider::DocumentProviderTrait>| {
			let OriginalURIClone = OriginalURI.clone();

			let NewTargetURIClone = NewTargetURI.clone();

			Box::pin(async move {
				Capability
					.SaveDocumentAs(OriginalURIClone, NewTargetURIClone)
					.await
			})
		},
	))
}

use std::sync::Arc;

use url::Url;

use super::Provider;
use crate::{Effect::Action, Error::Common};
