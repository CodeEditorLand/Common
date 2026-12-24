//! # Storage: the Memento storage contract
//!
//! ## Contract
//!
//! - Schema index: declares the `Storage` namespace and its `GetItem`,
//!   `Provider`, `SetItem` and `DTO` children only.
//! - `MUST NOT` define items here; each child owns its effect or contract and
//!   its refusals.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Storage::Provider` owns the
//!   storage contract, `Storage::GetItem` and `Storage::SetItem` the per-key
//!   effect constructors.

/// Effect constructor for retrieving a single storage item by key.
pub mod GetItem;

/// Storage-change and entry DTOs.
pub mod DTO;

/// Trait for persistent key-value storage for extensions (Memento API).
pub mod Provider;

/// Effect constructor for storing a single item by key.
pub mod SetItem;
