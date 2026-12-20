//! # Workspace::Name: the workspace name
//!
//! ## Contract
//!
//! - `Fn() -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum,
//!   Option<String>>`: builds an effect that calls
//!   `Provider::Trait::GetWorkSpaceName` and resolves to the current
//!   workspace's display name, or `None` when it has none.
//!
//! ## Limits
//!
//! - Does not derive a name itself: `Workspace::Provider` answers and returns
//!   its own error through `Common::Enum`.
//! - Does not execute the effect: the returned `Action::Struct` runs when the
//!   caller applies it with a provider.

use std::sync::Arc;

use super::Provider;

use crate::{Effect::Action, Error::Common};

/// Builds an effect that retrieves the display name of the current workspace
/// through `Provider::Trait`.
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
