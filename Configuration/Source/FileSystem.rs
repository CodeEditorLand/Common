//! # FileSystem Service
//!
//! ## What this is
//!
//! The module interface for the FileSystem service contract: the `Reader`,
//! `Writer` and `Watcher` traits, their DTOs, and one `Action::Struct`
//! constructor per filesystem operation.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `FileSystem::Reader` and
//!   `FileSystem::Writer` own their contracts and refusals.
//! Schema index: `FileSystem` declares the `FileSystem` namespace and its
//! children.

// --- Trait Definitions ---
/// Trait for reading files and listing directories.
pub mod Reader;

/// Trait for writing files and creating directories.
pub mod Writer;

/// Trait for watching file system changes.
pub mod Watcher;

// --- Data Transfer Objects ---
/// DTOs for the FileSystem service.
pub mod DTO;

// --- Effect Constructors ---
/// Effect constructor for copying files.
pub mod Copy;

/// Effect constructor for creating directories.
pub mod CreateDirectory;

/// Effect constructor for creating files.
pub mod CreateFile;

/// Effect constructor for deleting files or directories.
pub mod Delete;

/// Effect constructor for reading directory contents.
pub mod ReadDirectory;

/// Effect constructor for reading file contents.
pub mod ReadFile;

/// Effect constructor for renaming files or directories.
pub mod Rename;

/// Effect constructor for getting file metadata (stat).
pub mod StatFile;

/// Effect constructor for writing binary data to a file.
pub mod WriteFileBytes;

/// Effect constructor for writing string data to a file.
pub mod WriteFileString;
