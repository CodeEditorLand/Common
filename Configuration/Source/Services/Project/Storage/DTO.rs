//! # Storage::DTO: storage-change data transfer objects
//!
//! ## Contract
//!
//! - `StorageChangeEvent::DTOStorageChangeEvent`: the scope flag and keys
//!   changed by one storage change, fields serialised `camelCase`.
//! - `StorageEntry::DTOStorageEntry`: one key/value pair as returned by an
//!   enumeration, fields serialised `camelCase`.
//!
//! ## Limits
//!
//! - Does not hold the whole store: `Storage::Provider` owns reads and writes.

/// The keys changed in one storage scope.
pub mod StorageChangeEvent;

/// One stored key/value pair.
pub mod StorageEntry;
