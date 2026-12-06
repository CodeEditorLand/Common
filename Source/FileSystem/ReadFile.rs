//! # ReadFile Effect
//!
//! Defines the `Action::Struct` for reading the entire content of a file.
//!
//! Exports: `Fn`.

use std::{path::PathBuf, sync::Arc};

use super::Reader;
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will read the entire contents of a
/// file at the specified path into a byte vector.
/// It uses the `FileSystemReader` capability from the environment to perform
/// the actual file I/O.
///
/// # Parameters
/// * `Path`: The `PathBuf` of the file to read.
///
/// # Returns
/// An `Action::Struct` that resolves with a `Vec<u8>` containing the file's
/// content.
pub fn Fn(
	Path:PathBuf,
) -> Action::Struct<Arc<dyn Reader::Trait>, Common::Enum, Vec<u8>> {
	Action::Struct::New(Arc::new(move |Reader:Arc<dyn Reader::Trait>| {
		let PathClone = Path.clone();

		Box::pin(async move { Reader.ReadFile(&PathClone).await })
	}))
}
