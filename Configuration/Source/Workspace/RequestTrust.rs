//! # Workspace::RequestTrust: ask the user to trust the workspace
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that prompts the user to grant or deny trust
//! to the current workspace through the `Workspace::Provider::Trait`
//! capability, resolving to a `bool`.
//!
//! ## What it refuses
//!
//! - Nothing locally: `RequestWorkSpaceTrust` returns the provider's own error
//!   through `Common::Enum`.

use std::sync::Arc;

use serde_json::Value;

use super::Provider;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will prompt the user to grant or
/// deny trust to the current workspace via a UI dialog.
/// It uses the `Workspace::Provider::Trait` capability from the environment,
/// which in turn will likely use the `UserInterfaceProvider` to show the
/// dialog.
///
/// # Parameters
/// * `Options`: An optional `serde_json::Value` that can contain additional
///   information or options for the trust prompt.
///
/// # Returns
/// An `Action::Struct` that resolves with a `bool` indicating whether trust was
/// granted.
pub fn Fn(
	Options:Option<Value>,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, bool> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
		let OptionsClone = Options.clone();

		Box::pin(
			async move { Capability.RequestWorkSpaceTrust(OptionsClone).await },
		)
	}))
}
