//! # Error Service
//!
//! ## What this is
//!
//! The module interface for the application's universal structured error
//! type; it declares the `Error` namespace and its children.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Error::Common` owns the
//!   error variants and their refusals.
//! Schema index: `Error` declares the `Error` namespace and its children.

/// The universal, structured error enum for the entire application.
pub mod Common;
