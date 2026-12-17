//! # Workspace::OpenFile: open a file in an editor
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that asks the `Workspace::Provider::Trait`
//! capability to open a file path in an editor.
//!
//! ## What it refuses
//!
//! - Nothing locally: `OpenFile` returns the provider's own error through
//!   `Common::Enum`.

use std::{path::PathBuf, sync::Arc};

use super::Provider;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will request that the host
/// application open the specified file path in an editor.
/// It uses the `Workspace::Provider::Trait` capability from the environment.
/// The actual implementation will likely involve creating a new document model
/// (if one doesn't exist) and sending an event to the UI to reveal an editor
/// for it.
///
/// # Parameters
/// * `Path`: The `PathBuf` of the file to open.
///
/// # Returns
/// An `Action::Struct` that resolves to `()` on success.
pub fn Fn(
	Path:PathBuf,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, ()> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
		let PathClone = Path.clone();

		Box::pin(async move { Capability.OpenFile(PathClone).await })
	}))
}
