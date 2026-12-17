//! # Workspace::ConfigurationPath: read the workspace file path
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that retrieves the path of the current
//! workspace's configuration file (for example the `.code-workspace` file)
//! from the `Workspace::Provider::Trait` capability.
//!
//! ## What it refuses
//!
//! - Nothing locally: `GetWorkSpaceConfigurationPath` returns the provider's
//!   own error through `Common::Enum`, and `None` when no workspace file is
//!   open.

use std::{path::PathBuf, sync::Arc};

use super::Provider;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will retrieve the file path of the
/// current workspace's configuration file (e.g., the `.code-workspace` file).
/// It uses the `Workspace::Provider::Trait` capability from the environment.
///
/// # Returns
/// An `Action::Struct` that resolves with an `Option<PathBuf>`, containing the
/// path if a workspace configuration file is open, or `None` otherwise.
pub fn Fn()
-> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, Option<PathBuf>> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
		Box::pin(
			async move { Capability.GetWorkSpaceConfigurationPath().await },
		)
	}))
}
