//! # Diagnostic::GetAll: read every diagnostic
//!
//! ## What this is
//!
//! An `Action::Struct` that, when executed, returns every diagnostic the host
//! currently holds, optionally filtered to one resource URI.
//!
//! ## Why it exists
//!
//! The problems panel needs the whole store; a single editor needs one URI.
//! One effect answers both, so no caller keeps its own copy.
//!
//! ## What it refuses
//!
//! - A reshaped result: the tuples cross the wire as the DTO the caller
//!   expects.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use serde_json::Value;

use super::Manager;
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will retrieve all diagnostics
/// currently managed by the host, with an option to filter for a specific
/// resource URI.
///
/// # Parameters
/// * `ResourceURIFilterOption`: An `Option<Value>` containing a serialized
///   `URIComponents` DTO. If `Some`, only diagnostics for that URI will be
///   returned. If `None`, all diagnostics for all resources are returned.
///
/// # Returns
/// An `Action::Struct` that resolves with a `serde_json::Value` representing an
/// array of `[URIComponents, MarkerDataDTO[]]` tuples.
pub fn Fn(
	ResourceURIFilterOption:Option<Value>,
) -> Action::Struct<Arc<dyn Manager::Trait>, Common::Enum, Value> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Manager::Trait>| {
		let FilterClone = ResourceURIFilterOption.clone();

		Box::pin(async move { Capability.GetAllDiagnostics(FilterClone).await })
	}))
}
