//! # Diagnostic::GetAll: read every diagnostic
//!
//! ## Contract
//!
//! - `Fn(ResourceURIFilterOption: Option<Value>) ->
//!   Action::EffectActionRow<Arc<dyn Manager::DiagnosticManager>, Common::Enum,
//!   Value>`: builds an effect that calls
//!   `Manager::DiagnosticManager::GetAllDiagnostics(ResourceURIFilterOption)`.
//! - `MUST NOT` reshape or filter the result: the effect returns the
//!   capability's `Value` unchanged (mechanism: the closure returns
//!   `GetAllDiagnostics(...).await`).
//!
//! ## Limits
//!
//! - Does not guarantee the result's array shape or ordering:
//!   `Manager::DiagnosticManager` owns the encoding.
//! - Does not validate `ResourceURIFilterOption`; the manager decodes it.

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
/// An `Action::EffectActionRow` that resolves with a `serde_json::Value`
/// representing an array of `[URIComponents, MarkerDataDTO[]]` tuples. The
/// effect propagates `Common::Enum` from `GetAllDiagnostics`.
pub fn Fn(
	ResourceURIFilterOption: Option<Value>,
) -> Action::EffectActionRow<
	Arc<dyn Manager::DiagnosticManager>,
	Common::ErrorCommon,
	Value,
> {
	Action::EffectActionRow::New(Arc::new(
		move |Capability: Arc<dyn Manager::DiagnosticManager>| {
			let FilterClone = ResourceURIFilterOption.clone();

			Box::pin(
				async move { Capability.GetAllDiagnostics(FilterClone).await },
			)
		},
	))
}

use std::sync::Arc;

use serde_json::Value;

use super::Manager;
use crate::{Effect::Action, Error::Common};
