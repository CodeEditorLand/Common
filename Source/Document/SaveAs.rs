//! # Document::SaveAs: save a document elsewhere
//!
//! ## What this is
//!
//! An `Action::Struct` that, when executed, saves a document to a new location,
//! prompting the user when no target is supplied.
//!
//! ## Why it exists
//!
//! "Save As" is one operation with two inputs: where it is and where it goes.
//! The effect carries both and returns the final URI, or `None` on cancel.
//!
//! ## What it refuses
//!
//! - An invented target: with `None`, the host asks the user rather than
//!   guessing.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use url::Url;

use super::Provider;
use crate::{
	Effect::Action,
	Error::Common,
};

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
/// final `Url` of the saved file or `None` if the operation was cancelled.
pub fn Fn(
	OriginalURI:Url,

	NewTargetURI:Option<Url>,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, Option<Url>> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
		let OriginalURIClone = OriginalURI.clone();

		let NewTargetURIClone = NewTargetURI.clone();

		Box::pin(async move {
			Capability
				.SaveDocumentAs(OriginalURIClone, NewTargetURIClone)
				.await
		})
	}))
}
