//! # Storage Service
//!
//! ## What this is
//!
//! The module interface for the Storage service contract: Memento-style
//! persistent key-value storage for extensions, with both the batch API
//! (`GetAllStorage`, `SetAllStorage`) and the legacy per-key API; it declares
//! the `Storage` namespace and its `GetItem`, `Provider` and `SetItem`
//! children.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Storage::Provider` owns
//!   the storage contract and its refusals.
//! Schema index: `Storage` declares the `Storage` namespace and its children.

/// Effect constructor for retrieving a single storage item by key.
pub mod GetItem;

/// Trait for persistent key-value storage for extensions (Memento API).
pub mod Provider;

/// Effect constructor for storing a single item by key.
pub mod SetItem;
