//! # FileSystem::Contract: filesystem reader, writer, watcher, provider and DTO contracts

/// Trait for reading files and listing directories.
pub mod Reader;

/// Trait for writing files and creating directories.
pub mod Writer;

/// Trait for watching file system changes.
pub mod Watcher;

/// Trait for extension-contributed file system providers (`workspace.fs`).
pub mod Provider;

/// DTOs for the FileSystem service.
pub mod DTO;
