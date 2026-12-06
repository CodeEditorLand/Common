//! # Diagnostic::Clear: withdraw an owner's diagnostics
//!
//! ## What this is
//!
//! An `Action::Struct` that, when executed, clears every diagnostic previously
//! reported by one owner.
//!
//! ## Why it exists
//!
//! An extension that is disposed of, or a linter that re-runs and finds
//! nothing, must leave no stale marker behind. One effect withdraws an owner's
//! whole set.
//!
//! ## What it refuses
//!
//! - A partial clear: the owner is the unit, not the individual marker.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use super::Manager;
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will clear all diagnostics for a
/// given owner.
///
/// # Parameters
/// * `Owner`: A string identifying the source of the diagnostics to be cleared
///   (e.g., 'typescript-linter').
///
/// # Returns
/// An `Action::Struct` that resolves to `()` on success.
pub fn Fn(
	Owner:String,
) -> Action::Struct<Arc<dyn Manager::Trait>, Common::Enum, ()> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Manager::Trait>| {
		let OwnerClone = Owner.clone();

		Box::pin(async move { Capability.ClearDiagnostics(OwnerClone).await })
	}))
}
