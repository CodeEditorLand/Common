//! # Testing Service
//!
//! ## What this is
//!
//! The module interface for the Test service contract, which manages test
//! controllers, test runs and test results mirroring the `vscode.test` API;
//! it declares the `Testing` namespace and its `Controller` child.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Testing::Controller`
//!   owns the test-run contract and its refusals.
//! Schema index: `Testing` declares the `Testing` namespace and its children.

/// Trait for managing test controllers and test runs.
pub mod Controller;
