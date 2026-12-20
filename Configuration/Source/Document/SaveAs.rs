//! # Document::SaveAs: save a document elsewhere
//!
//! ## Contract
//!
//! - `Fn(OriginalURI: Url, NewTargetURI: Option<Url>) -> Action::Struct<
//!   Arc<dyn Provider::Trait>, Common::Enum, Option<Url>>`: builds an effect
//!   that calls `Provider::Trait::SaveDocumentAs(OriginalURI, NewTargetURI)`.
//! - `MUST` forward `NewTargetURI` unchanged: `None` asks the provider to
//!   prompt rather than guessing a target (mechanism: `Option<Url>` parameter).
//!
//! ## Limits
//!
//! - Does not display the prompt itself or guarantee a target is chosen:
//!   `Provider::Trait` owns the prompt and a cancelled save returns `None`.
//! - Propagates `Common::Enum` from `SaveDocumentAs` unchanged.

use std::sync::Arc;

use url::Url;

use super::Provider;

use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will save a document to a new
/// location.
///
/// # Parameters
/// * `OriginalURI`: The `Url` of the document to save.
/// * `NewTargetURI`: An optional `Url` for the new save location. If `None`, a
///   save dialog should be shown to the user.
///
/// # Returns
/// An `Action::Struct` that resolves with an `Option<Url>`, containing the
/// final `Url` of the saved file or `None` if the operation was cancelled. The
/// effect propagates `Common::Enum` from `SaveDocumentAs`.
pub fn Fn(
	OriginalURI:Url,

	NewTargetURI:Option<Url>,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, Option<Url>> {

	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
		let OriginalURIClone = OriginalURI.clone();

		let NewTargetURIClone = NewTargetURI.clone();

		Box::pin(async move {
			Capability.SaveDocumentAs(OriginalURIClone, NewTargetURIClone).await
		})
	}))
}
