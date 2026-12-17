//! # FileSystemStatDTO
//!
//! ## What this is
//!
//! The serializable metadata for a filesystem entry (analogous to VS Code's
//! `FileStat`): type bitmask, creation/modification times in milliseconds,
//! size in bytes and optional permissions, plus the `Mapping` child for the
//! native `IStat` transfer.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the provider
//!   owns stat errors.

use serde::{Deserialize, Serialize};

/// The declared transfer to the native `IStat` shape: field names, units and
/// loss.
pub mod Mapping;

/// A serializable struct that represents metadata for a filesystem entry.
/// This DTO is returned by the `StatFile` effect and is analogous to VS Code's
/// `FileStat` interface, providing essential information like file type, size,

/// and modification times.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// A bitmask representing the type of the file.
	/// @see FileTypeDTO
	pub FileType:u8,

	/// The creation time of the file in milliseconds since the UNIX epoch.
	pub CreationTime:u64,

	/// The last modification time of the file in milliseconds since the UNIX
	/// epoch.
	pub ModificationTime:u64,

	/// The size of the file in bytes.
	pub Size:u64,

	/// An optional bitmask representing the file's permissions. This is
	/// platform-specific and may not always be available.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Permissions:Option<u32>,
}
