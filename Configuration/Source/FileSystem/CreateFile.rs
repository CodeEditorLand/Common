//! # CreateFile Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that creates a new, empty file through the
//! `FileSystem::Writer::Trait` capability.
//!
//! ## What it refuses
//!
//! - An existing file: `Writer.CreateFile` returns its own error through
//!   `Common::Enum`; the operation is not intended to overwrite.

use std::{path::PathBuf, sync::Arc};

use super::Writer;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will create a new, empty file at the
/// specified path.
/// It uses the `FileSystemWriter` capability from the environment to perform
/// the actual file I/O. This operation will typically fail if the file already
/// exists, as it is not intended to overwrite.
///
/// # Parameters
/// * `Path`: The `PathBuf` of the file to create.
///
/// # Returns
/// An `Action::Struct` that resolves to `()` on success.
pub fn Fn(
	Path:PathBuf,
) -> Action::Struct<Arc<dyn Writer::Trait>, Common::Enum, ()> {
	Action::Struct::New(Arc::new(move |Writer:Arc<dyn Writer::Trait>| {
		let PathClone = Path.clone();

		Box::pin(async move { Writer.CreateFile(&PathClone).await })
	}))
}
