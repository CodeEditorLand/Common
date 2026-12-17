//! # WriteFileString Effect
//!
//! ## What this is
//!
//! Convenience `Action::Struct` that converts a `String` to bytes and
//! delegates to `WriteFileBytes::Fn`, with `Create`/`Overwrite` flags.
//!
//! ## What it refuses
//!
//! - Nothing locally: the wrapped `WriteFileBytes` effect returns the
//!   provider's own error through `Common::Enum`.

use std::{path::PathBuf, sync::Arc};

use super::WriteFileBytes;
use crate::{Effect::Action, Error::Common, FileSystem::Writer};

/// Creates a convenience effect that writes string content to a file.
/// A wrapper around `WriteFileBytes`. It first converts the provided `String`
/// into a byte vector (`Vec<u8>`) and then delegates to the `WriteFileBytes`
/// effect constructor. This simplifies call sites that are working with text
/// data.
///
/// # Parameters
/// * `Path`: The `PathBuf` of the file to write to.
/// * `Content`: The `String` content to be written.
/// * `Create`: If `true`, the file will be created if it does not exist.
/// * `Overwrite`: If `true`, an existing file will be overwritten.
///
/// # Returns
/// An `Action::Struct` that resolves to `()` on success and requires the
/// `FileSystemWriter` capability.
pub fn Fn(
	Path:PathBuf,

	Content:String,

	Create:bool,

	Overwrite:bool,
) -> Action::Struct<Arc<dyn Writer::Trait>, Common::Enum, ()> {
	WriteFileBytes::Fn(Path, Content.into_bytes(), Create, Overwrite)
}
