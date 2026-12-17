//! # ReadDirectory Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that reads a directory's entries through the
//! `FileSystem::Reader::Trait` capability, resolving to `(name, Type::Enum)`
//! pairs.
//!
//! ## What it refuses
//!
//! - Nothing locally: `Reader.ReadDirectory` returns its own error through
//!   `Common::Enum`.

use std::{path::PathBuf, sync::Arc};

use super::{DTO::Type, Reader};
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will read the entries of a directory
/// at the specified path.
/// It uses the `FileSystemReader` capability from the environment to perform
/// the actual file I/O.
///
/// # Parameters
/// * `Path`: The `PathBuf` of the directory to read.
///
/// # Returns
/// An `Action::Struct` that resolves with a `Vec` of tuples, where each tuple
/// contains the entry's name (`String`) and its `FileTypeDTO`.
pub fn Fn(
	Path:PathBuf,
) -> Action::Struct<
	Arc<dyn Reader::Trait>,
	Common::Enum,
	Vec<(String, Type::Enum)>,
> {
	Action::Struct::New(Arc::new(move |Reader:Arc<dyn Reader::Trait>| {
		let PathClone = Path.clone();

		Box::pin(async move { Reader.ReadDirectory(&PathClone).await })
	}))
}
