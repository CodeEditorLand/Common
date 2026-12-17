//! # Secret Service
//!
//! ## What this is
//!
//! The module interface for the Secret service contract: secure storage for
//! extensions backed by the OS keychain or credential store, with its
//! `Provider` trait and `Delete`, `Get` and `Store` constructors; it declares
//! the `Secret` namespace and its children.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Secret::Provider` owns
//!   the keychain contract and its refusals.
//! Schema index: `Secret` declares the `Secret` namespace and its children.

/// Effect constructor for deleting a stored secret.
pub mod Delete;

/// Effect constructor for retrieving a stored secret.
pub mod Get;

/// Trait for accessing the OS keychain or credential store.
pub mod Provider;

/// Effect constructor for storing a new secret.
pub mod Store;
