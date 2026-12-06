//! # Diagnostic::Set: report an owner's diagnostics
//!
//! ## What this is
//!
//! An `Action::Struct` that, when executed, sets or updates the diagnostics one
//! owner reports against a set of resources.
//!
//! ## Why it exists
//!
//! This is the primary way an extension reports problems to the host. One
//! effect replaces the owner's entries, so a re-run never leaves a stale
//! marker.
//!
//! ## What it refuses
//!
//! - A silent merge: the entry list replaces the owner's previous set.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use serde_json::Value;

use super::Manager;
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will set or update diagnostics for a
/// given owner.
///
/// # Parameters
/// * `Owner`: A string identifying the source of the diagnostics (e.g.,
///   'typescript-linter').
/// * `EntriesDTOValue`: A `serde_json::Value` representing an array of entries.
///   Each entry is a tuple: `[URIComponentsValue,
///   Option<Vec<MarkerDataDTOAsValue>>]`.
///
/// # Returns
/// An `Action::Struct` that resolves to `()` on success.
pub fn Fn(
	Owner:String,

	EntriesDTOValue:Value,
) -> Action::Struct<Arc<dyn Manager::Trait>, Common::Enum, ()> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Manager::Trait>| {
		let OwnerClone = Owner.clone();

		let EntriesClone = EntriesDTOValue.clone();

		Box::pin(async move {
			Capability
				.SetDiagnostics(OwnerClone, EntriesClone)
				.await
		})
	}))
}
