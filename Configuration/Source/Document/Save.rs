//! # Document::Save: save one document
//!
//! ## Contract
//!
//! - `Fn(URI: Url) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum,
//!   bool>`: builds an effect that calls `Provider::Trait::SaveDocument(URI)`.
//! - `MUST NOT` swallow a failure: the effect returns the provider's
//!   `Result<bool, Common::Enum>` unchanged (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not write the file or define what `false` means; `Provider::Trait`
//!   owns the save.

use std::sync::Arc;

use url::Url;

use super::Provider;

use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will save the document at the
/// specified URI.
///
/// # Parameters
/// * `URI`: The `Url` of the document to save.
///
/// # Returns
/// An `Action::Struct` that resolves with a `bool` indicating whether the save
/// operation was successful, or `Common::Enum` from `SaveDocument` on failure.
pub fn Fn(
	URI:Url,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, bool> {

	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
		let URIClone = URI.clone();

		Box::pin(async move { Capability.SaveDocument(URIClone).await })
	}))
}
