//! # Secret Service
//!
//! Defines the abstract contract for the Secret service, which provides secure
//! storage capabilities for extensions, typically by integrating with the
//! operating system's keychain or credential store. Includes the provider trait
//! and `Action::Struct` constructors for all secret management operations.
//!
//! Schema index: `Secret` declares the `Secret` namespace and its children.

/// Effect constructor for deleting a stored secret.
pub mod Delete;

/// Effect constructor for retrieving a stored secret.
pub mod Get;

/// Trait for accessing the OS keychain or credential store.
pub mod Provider;

/// Effect constructor for storing a new secret.
pub mod Store;
