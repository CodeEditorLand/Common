//! # StatFile Effect
//!
//! Defines the `Action::Struct` for retrieving metadata about a file or
//! directory.
//!
//! Exports: `Fn`.

use std::{path::PathBuf, sync::Arc};

use super::{
	DTO::DTO::Stat,
	Reader,
};
use crate::{
	Effect::Action,
	Error::Common,
};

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
