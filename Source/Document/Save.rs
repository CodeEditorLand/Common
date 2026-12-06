//! # Document::Save: save one document
//!
//! ## What this is
//!
//! An `Action::Struct` that, when executed, saves the document at a given URI to
//! its persisted location.
//!
//! ## Why it exists
//!
//! A save takes the host's in-memory content and writes it. The effect names
//! the document; the host owns the write and reports success.
//!
//! ## What it refuses
//!
//! - A silent failure: the effect returns whether the save succeeded.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use url::Url;

use super::Provider;
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will save the document at the
/// specified URI.
///
/// # Parameters
/// * `URI`: The `Url` of the document to save.
///
/// # Returns
/// An `Action::Struct` that resolves with a `bool` indicating whether the save
/// operation was successful.
pub fn Fn(
	URI:Url,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, bool> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
		let URIClone = URI.clone();

		Box::pin(async move { Capability.SaveDocument(URIClone).await })
	}))
}
