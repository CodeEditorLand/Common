//! # Diagnostic::Clear: withdraw an owner's diagnostics
//!
//! ## Contract
//!
//! - `Fn(Owner: String) -> Action::EffectActionRow<Arc<dyn
//!   Manager::DiagnosticManager>, Common::Enum, ()>`: builds an effect that
//!   calls `Manager::DiagnosticManager::ClearDiagnostics(Owner)`.
//! - `MUST` clear the owner's whole set, not an individual marker (mechanism:
//!   `ClearDiagnostics` takes only `Owner`, with no resource or marker
//!   selector).
//!
//! ## Limits
//!
//! - Does not report which diagnostics existed before clearing; the manager
//!   owns the store.
//! - Propagates `Common::Enum` from `ClearDiagnostics` unchanged.

/// Creates an effect that, when executed, will clear all diagnostics for a
/// given owner.
///
/// # Parameters
/// * `Owner`: A string identifying the source of the diagnostics to be cleared
///   (e.g., 'typescript-linter').
///
/// # Returns
/// An `Action::EffectActionRow` that resolves to `()` on success. The effect
/// propagates `Common::Enum` from `ClearDiagnostics`.
pub fn Fn(
	Owner: String,
) -> Action::EffectActionRow<
	Arc<dyn Manager::DiagnosticManager>,
	Common::ErrorCommon,
	(),
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Manager::DiagnosticManager>| {
			let OwnerClone = Owner.clone();

			Box::pin(
				async move { Capability.ClearDiagnostics(OwnerClone).await },
			)
		},
	))
}

use std::sync::Arc;

use super::Manager;
use crate::{Effect::Action, Error::Common};
