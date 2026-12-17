//! # CreateDirectory Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that creates a directory through the
//! `FileSystem::Writer::Trait` capability, optionally recursively.
//!
//! ## What it refuses
//!
//! - Nothing locally: `Writer.CreateDirectory` returns its own error through
//!   `Common::Enum`.

use std::{path::PathBuf, sync::Arc};

use super::Writer;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will create a new directory at the
/// specified path.
/// It uses the `FileSystemWriter` capability from the environment to perform
/// the actual file I/O.
///
/// # Parameters
/// * `Path`: The `PathBuf` of the directory to create.
/// * `Recursive`: If `true`, creates all parent directories as needed.
///
/// # Returns
/// An `Action::Struct` that resolves to `()` on success.
pub fn Fn(
	Path:PathBuf,

	Recursive:bool,
) -> Action::Struct<Arc<dyn Writer::Trait>, Common::Enum, ()> {
	Action::Struct::New(Arc::new(move |Writer:Arc<dyn Writer::Trait>| {
		let PathClone = Path.clone();

		Box::pin(
			async move { Writer.CreateDirectory(&PathClone, Recursive).await },
		)
	}))
}
