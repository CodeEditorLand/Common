//! # FileSystem::CreateFile: create an empty file
//!
//! ## Contract
//!
//! - `Fn(Path: PathBuf) -> Action::Struct<Arc<dyn Writer::Trait>, Common::Enum,
//!   ()>`: builds an effect that calls `Writer::Trait::CreateFile(Path)`.
//! - `MUST NOT` overwrite an existing file; an existing path surfaces the
//!   provider's error (mechanism: `Writer::Trait::CreateFile` `Result`).
//!
//! ## Limits
//!
//! - Does not create the file or define the error for an existing path;
//!   `Writer::Trait` owns the operation.

use std::{path::PathBuf, sync::Arc};

use crate::FileSystem::Writer;
use crate::{Effect::Action, Error::Common};

/// Builds an effect that creates a new, empty file at `Path` through
/// `Writer::Trait`.
///
/// # Errors
///
/// The returned effect resolves to `Common::Enum` when
/// `Writer::Trait::CreateFile` fails, including when the file already exists.
pub fn Fn(
	Path:PathBuf,
) -> Action::Struct<Arc<dyn Writer::Trait>, Common::Enum, ()> {
	Action::Struct::New(Arc::new(move |Writer:Arc<dyn Writer::Trait>| {
		let PathClone = Path.clone();

		Box::pin(async move { Writer.CreateFile(&PathClone).await })
	}))
}
