//! # Workspace::Name: the workspace name
//!
//! Defines the `Action::Struct` for retrieving the name of the current
//! workspace.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use super::Provider;
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will retrieve the display name of the
/// current workspace.
/// It uses the `Workspace::Provider::Trait` capability from the environment to perform
/// the operation.
///
/// # Returns
/// An `Action::Struct` that resolves with an `Option<String>` containing the
/// workspace name.
pub fn Fn()
-> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, Option<String>> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
		Box::pin(async move { Capability.GetWorkspaceName().await })
	}))
}
