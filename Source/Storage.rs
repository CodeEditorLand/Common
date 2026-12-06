//! # Storage Service
//!
//! Defines the abstract contract for the Storage service, which provides
//! Memento-style persistent key-value storage for extensions. Includes the
//! provider trait and `Action::Struct` constructors for all storage operations.
//!
//! The contract carries both the batch-oriented API (`GetAllStorage`,
//! `SetAllStorage`) and the legacy per-key API.
//!
//! Schema index: `Storage` declares the `Storage` namespace and its children.

/// Effect constructor for retrieving a single storage item by key.
pub mod GetItem;

/// Trait for persistent key-value storage for extensions (Memento API).
pub mod Provider;

/// Effect constructor for storing a single item by key.
pub mod SetItem;
