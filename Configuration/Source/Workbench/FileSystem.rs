//! # FileSystem: the filesystem service contract
//!
//! ## Contract
//!
//! - Declares `Reader`, `Writer`, `Watcher`, `Provider`, `DTO` and one effect
//!   constructor per filesystem operation.
//! - `MUST NOT` open a second I/O path: every effect in this context reaches
//!   the filesystem through `Reader::ContractReader` or `Writer::ContractWriter`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `FileSystem::Reader` and
//!   `FileSystem::Writer` own their contracts and refusals.
//!
//! Schema index: `FileSystem` declares the `FileSystem` namespace and its
//! children.

/// filesystem reader, writer, watcher, provider and DTO contracts
pub mod Contract;

/// filesystem read effect constructors
pub mod Read;

/// filesystem write, copy, create, delete and rename effect constructors
pub mod Write;

pub use Contract::{DTO, Provider, Reader, Watcher, Writer};

pub use Read::{ReadDirectory, ReadFile, StatFile};

pub use Write::{

	Copy,

	CreateDirectory,

	CreateFile,

	Delete,

	Rename,

	WriteFileBytes,

	WriteFileString,
};
