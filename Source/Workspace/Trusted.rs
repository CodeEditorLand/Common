//! # Workspace::Trusted: is the workspace trusted
//!
//! Defines the `Action::Struct` for checking if the current workspace is trusted.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use super::Provider;
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will check if the current workspace
/// is considered trusted by the user.
/// Workspace Trust is a security feature that restricts certain operations
/// (like automatic task execution) in untrusted folders.
/// It uses the `Workspace::Provider::Trait` capability from the environment.
///
/// # Returns
/// An `Action::Struct` that resolves with a `bool` indicating the trust state.
pub fn Fn()
-> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, bool> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
		Box::pin(async move { Capability.IsWorkspaceTrusted().await })
	}))
}
