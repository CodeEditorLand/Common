//! # FileSystem::WriteFileString: write text to a file
//!
//! ## Contract
//!
//! - `Fn(Path: PathBuf, Content: String, Create: bool, Overwrite: bool) ->
//!   Action::Struct<Arc<dyn Writer::Trait>, Common::Enum, ()>`: converts
//!   `Content` with `String::into_bytes` and delegates to `WriteFileBytes::Fn`.
//! - `MUST NOT` encode or transform the text: bytes are UTF-8 exactly as
//!   `String` holds them (mechanism: `String::into_bytes`).
//!
//! ## Limits
//!
//! - Does not write the file or define the error; the wrapped `WriteFileBytes`
//!   effect and `Writer::Trait` own the operation.

use std::{path::PathBuf, sync::Arc};

use crate::FileSystem::WriteFileBytes;
use crate::{Effect::Action, Error::Common, FileSystem::Writer};

/// Builds an effect that writes `Content` to the file at `Path` as UTF-8 bytes
/// through `WriteFileBytes::Fn`.
///
/// # Errors
///
/// The returned effect resolves to `Common::Enum` when
/// `Writer::Trait::WriteFile` fails.
pub fn Fn(
	Path:PathBuf,

	Content:String,

	Create:bool,

	Overwrite:bool,
) -> Action::Struct<Arc<dyn Writer::Trait>, Common::Enum, ()> {
	WriteFileBytes::Fn(Path, Content.into_bytes(), Create, Overwrite)
}
