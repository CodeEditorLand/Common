//! # FileSystem::CreateDirectory: create a directory
//!
//! ## Contract
//!
//! - `Fn(Path: PathBuf, Recursive: bool) -> Action::Struct<Arc<dyn
//!   Writer::Trait>, Common::Enum, ()>`: builds an effect that calls
//!   `Writer::Trait::CreateDirectory(Path, Recursive)`.
//! - `MUST NOT` swallow a failure: the effect returns the provider's
//!   `Result<(), Common::Enum>` unchanged (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not create the directory or decide what `Recursive` means;
//!   `Writer::Trait` owns the operation and its error.

use std::{path::PathBuf, sync::Arc};

use crate::FileSystem::Writer;
use crate::{Effect::Action, Error::Common};

/// Builds an effect that creates a directory at `Path` through `Writer::Trait`.
///
/// # Errors
///
/// The returned effect resolves to `Common::Enum` when
/// `Writer::Trait::CreateDirectory` fails.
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
