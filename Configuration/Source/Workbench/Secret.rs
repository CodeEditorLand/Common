//! # Secret: the secret-storage service interface
//!
//! ## Contract
//!
//! - Schema index: declares the `Secret` namespace and its `Delete`, `Get`,
//!   `Provider` and `Store` children only.
//! - `MUST NOT` define items here; `Secret::Provider` owns the keychain
//!   contract and its refusals, and each constructor module owns its effect.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Secret::Provider` owns the
//!   keychain contract and its refusals.

/// Effect constructor for deleting a stored secret.
pub mod Delete;

/// Effect constructor for retrieving a stored secret.
pub mod Get;

/// Trait for accessing the OS keychain or credential store.
pub mod Provider;

/// Effect constructor for storing a new secret.
pub mod Store;
