//! # StatFile Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that retrieves metadata (type, size,
//! modification times) for a path through the `FileSystem::Reader::Trait`
//! capability, resolving to `Stat::Struct`.
//!
//! ## What it refuses
//!
//! - Nothing locally: `Reader.StatFile` returns its own error through
//!   `Common::Enum`.

use std::{path::PathBuf, sync::Arc};

use super::{DTO::Stat, Reader};
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will retrieve metadata (such as file
/// type, size, and modification times) for a given path.
/// It uses the `FileSystemReader` capability from the environment to perform
/// the underlying `stat` system call asynchronously.
///
/// # Parameters
/// * `Path`: The `PathBuf` of the file or directory to stat.
///
/// # Returns
/// An `Action::Struct` that resolves with a `FileSystemStatDTO`.
pub fn Fn(
	Path:PathBuf,
) -> Action::Struct<Arc<dyn Reader::Trait>, Common::Enum, Stat::Struct> {
	Action::Struct::New(Arc::new(move |Reader:Arc<dyn Reader::Trait>| {
		let PathClone = Path.clone();

		Box::pin(async move { Reader.StatFile(&PathClone).await })
	}))
}
