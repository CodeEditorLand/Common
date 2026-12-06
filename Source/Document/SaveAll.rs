//! # Document::SaveAll: save every dirty document
//!
//! ## What this is
//!
//! An `Action::Struct` that, when executed, saves every document with unsaved
//! changes.
//!
//! ## Why it exists
//!
//! Closing a window or shutting down must not lose an edit. One effect walks
//! the open set and reports a result per document.
//!
//! ## What it refuses
//!
//! - A single result: each document's outcome is reported separately.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use super::Provider;
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will save all documents that have
/// unsaved changes.
///
/// # Parameters
/// * `IncludeUntitled`: If `true`, the operation will also attempt to save
///   untitled documents. This will typically trigger a "Save As..." dialog (via
///   the `UserInterfaceProvider`) for each untitled document.
///
/// # Returns
/// An `Action::Struct` that resolves with a `Vec<bool>`, where each boolean
/// corresponds to the success of saving a particular document.
pub fn Fn(
	IncludeUntitled:bool,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, Vec<bool>> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
		Box::pin(
			async move { Capability.SaveAllDocuments(IncludeUntitled).await },
		)
	}))
}
