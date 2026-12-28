//! # Profile: the one typed path-layout owner VS Code and the build expect
//!
//! ## Contract
//!
//! - Declares `Layout`: the one typed path-layout table for storage, runtime,
//!   build, manifest and test-output paths, plus the startup directories and
//!   default files under the app-data root.
//! - `MUST` be the one owner of those paths; Mountain's
//!   `Binary::Main::AppLifecycle` iterates the startup tables and every
//!   consumer reads the named constants derived from the one table.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Layout` owns the rows.
//!
//! Because: the startup directory list, the default-file seeds and the
//! build/test path literals were hand-written in several Elements; one typed
//! table lets every Element name the same layout and lets Rust and TypeScript
//! share one projection.

/// The user-data directories and default files under the app-data root.
pub mod Layout;
