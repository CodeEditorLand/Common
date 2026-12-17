//! # Workspace::Name: the workspace name
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that retrieves the display name of the
//! current workspace from the `Workspace::Provider::Trait` capability.
//!
//! ## What it refuses
//!
//! - Nothing locally: `GetWorkSpaceName` returns the provider's own error
//!   through `Common::Enum`.

use std::sync::Arc;

use super::Provider;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will retrieve the display name of the
/// current workspace.
/// It uses the `Workspace::Provider::Trait` capability from the environment to
/// perform the operation.
///
/// # Returns
/// An `Action::Struct` that resolves with an `Option<String>` containing the
/// workspace name.
pub fn Fn()
-> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, Option<String>> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
		Box::pin(async move { Capability.GetWorkSpaceName().await })
	}))
}
