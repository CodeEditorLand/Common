//! # WriteFileBytes Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that writes raw bytes to a file through the
//! `FileSystem::Writer::Trait` capability, with `Create` and `Overwrite`
//! flags.
//!
//! ## What it refuses
//!
//! - Nothing locally: `Writer.WriteFile` returns its own error through
//!   `Common::Enum`.

use std::{path::PathBuf, sync::Arc};

use super::Writer;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will write a vector of bytes to a
/// file at the specified path.
/// It uses the `FileSystemWriter` capability from the environment to perform
/// the actual file I/O.
///
/// # Parameters
/// * `Path`: The `PathBuf` of the file to write to.
/// * `Content`: The `Vec<u8>` content to be written.
/// * `Create`: If `true`, the file will be created if it does not exist.
/// * `Overwrite`: If `true`, an existing file will be overwritten.
///
/// # Returns
/// An `Action::Struct` that resolves to `()` on success.
pub fn Fn(
	Path:PathBuf,

	Content:Vec<u8>,

	Create:bool,

	Overwrite:bool,
) -> Action::Struct<Arc<dyn Writer::Trait>, Common::Enum, ()> {
	Action::Struct::New(Arc::new(move |Writer:Arc<dyn Writer::Trait>| {
		let PathClone = Path.clone();

		let ContentClone = Content.clone();

		Box::pin(async move {
			Writer.WriteFile(&PathClone, ContentClone, Create, Overwrite).await
		})
	}))
}
