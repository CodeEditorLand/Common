//! # Rename Effect
//!
//! ## What this is
//!
//! Declarative `Action::Struct` that renames or moves a file or directory
//! through the `FileSystem::Writer::Trait` capability, with an `Overwrite`
//! flag.
//!
//! ## What it refuses
//!
//! - Nothing locally: `Writer.Rename` returns its own error through
//!   `Common::Enum`.

use std::{path::PathBuf, sync::Arc};

use super::Writer;
use crate::{Effect::Action, Error::Common};

/// Creates an effect that, when executed, will rename (or move) a file or
/// directory from a source path to a target path.
/// It uses the `FileSystemWriter` capability from the environment to perform
/// the actual file I/O.
///
/// # Parameters
/// * `Source`: The `PathBuf` of the file or directory to rename.
/// * `Target`: The `PathBuf` of the new name or location.
/// * `Overwrite`: If `true`, an existing file or directory at the target path
///   will be overwritten.
///
/// # Returns
/// An `Action::Struct` that resolves to `()` on success.
pub fn Fn(
	Source:PathBuf,

	Target:PathBuf,

	Overwrite:bool,
) -> Action::Struct<Arc<dyn Writer::Trait>, Common::Enum, ()> {
	Action::Struct::New(Arc::new(move |Writer:Arc<dyn Writer::Trait>| {
		let SourceClone = Source.clone();

		let TargetClone = Target.clone();

		Box::pin(async move {
			Writer.Rename(&SourceClone, &TargetClone, Overwrite).await
		})
	}))
}
