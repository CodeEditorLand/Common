//! # FileSystem::DTO::Type::Bits::Record::Read: bit and state reads

/// The raw value.
pub mod Raw;

/// Whether every bit of `Flag` is set.
pub mod Contains;

/// Whether the entry is a regular file.
pub mod IsFile;

/// Whether the entry is a directory.
pub mod IsDirectory;

/// Whether the entry is a symbolic link.
pub mod IsSymbolicLink;

/// Whether the value can describe a real filesystem entry.
pub mod IsAdmissible;

/// The closed named variant this value maps to, when it has one.
pub mod ToEnum;
