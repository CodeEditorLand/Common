//! # Diagnostic::Set: report an owner's diagnostics
//!
//! ## Contract
//!
//! - `Fn(Owner: String, EntriesDTOValue: Value) ->
//!   Action::EffectActionRow<Arc<dyn Manager::DiagnosticManager>, Common::Enum,
//!   ()>`: builds an effect that calls
//!   `Manager::DiagnosticManager::SetDiagnostics(Owner, EntriesDTOValue)`.
//! - `MUST NOT` reshape the entry list: the effect forwards `Owner` and
//!   `EntriesDTOValue` unchanged (mechanism: the closure forwards both clones).
//!
//! ## Limits
//!
//! - Does not enforce replacement or merging of the owner's previous entries:
//!   `Diagnostic::Manager` owns the semantics.
//! - Propagates `Common::Enum` from `SetDiagnostics` unchanged.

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
/// An `Action::EffectActionRow` that resolves to `()` on success. The effect
/// propagates `Common::Enum` from `SetDiagnostics`.
pub fn Fn(
	Owner: String,

	EntriesDTOValue: Value,
) -> Action::EffectActionRow<
	Arc<dyn Manager::DiagnosticManager>,
	Common::ErrorCommon,
	(),
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Manager::DiagnosticManager>| {
			let OwnerClone = Owner.clone();

			let EntriesClone = EntriesDTOValue.clone();

			Box::pin(async move {
				Capability.SetDiagnostics(OwnerClone, EntriesClone).await
			})
		},
	))
}

use std::sync::Arc;

use serde_json::Value;

use super::Manager;
use crate::{Effect::Action, Error::Common};
