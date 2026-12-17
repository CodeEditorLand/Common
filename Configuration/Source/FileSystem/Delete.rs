//! # Delete Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that deletes a file or directory through the
//! `FileSystem::Writer::Trait` capability, with `Recursive` and `UseTrash`
//! flags.
//!
//! ## What it refuses
//!
//! - Nothing locally: `Writer.Delete` returns its own error through
//!   `Common::Enum`.

use std::{path::PathBuf, sync::Arc};

use super::Writer;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will delete a file or directory at
/// the specified path.
/// It uses the `FileSystemWriter` capability from the environment to perform
/// the actual file I/O.
///
/// # Parameters
/// * `Path`: The `PathBuf` of the file or directory to delete.
/// * `Recursive`: If `true`, deletes a directory and all its contents
///   recursively. This has no effect if the path is a file.
/// * `UseTrash`: If `true`, moves the item to the system's trash or recycling
///   bin instead of permanently deleting it.
///
/// # Returns
/// An `Action::Struct` that resolves to `()` on success.
pub fn Fn(
	Path:PathBuf,

	Recursive:bool,

	UseTrash:bool,
) -> Action::Struct<Arc<dyn Writer::Trait>, Common::Enum, ()> {
	Action::Struct::New(Arc::new(move |Writer:Arc<dyn Writer::Trait>| {
		let PathClone = Path.clone();

		Box::pin(
			async move { Writer.Delete(&PathClone, Recursive, UseTrash).await },
		)
	}))
}
