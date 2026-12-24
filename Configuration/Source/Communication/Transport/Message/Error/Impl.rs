//! # Transport::Error::Impl: trait implementations

/// Cloning drops the boxed cause.
pub mod ImplClone;

/// Displays the error.
pub mod ImplDisplay;

/// Compares every field except the boxed cause.
pub mod ImplEq;

/// Exposes the error as `std::error::Error`.
pub mod ImplError;

/// Compares every field except the boxed cause.
pub mod ImplPartialEq;
