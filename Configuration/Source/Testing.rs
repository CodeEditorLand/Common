//! # Testing Service
//!
//! Defines the abstract contract for the Test service, responsible for
//! managing test controllers, test runs, and test results, mirroring the
//! `vscode.test` API.
//!
//! Schema index: `Testing` declares the `Testing` namespace and its children.

/// Trait for managing test controllers and test runs.
pub mod Controller;
