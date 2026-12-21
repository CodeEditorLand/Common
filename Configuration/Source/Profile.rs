//! # Profile: the user-data profile layout VS Code expects
//!
//! ## Contract
//!
//! - Declares `Layout`: the startup directories and the default files under the
//!   app-data root.
//! - `MUST` be the one owner of those paths; Mountain's
//!   `Binary::Main::AppLifecycle` iterates them (mechanism: one table).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Layout` owns the rows.
//!
//! Because: the startup directory list and the default-file seeds were
//! hand-written in `AppLifecycle`; one shared table lets every Element name the
//! same user-data layout.

/// The user-data directories and default files under the app-data root.
pub mod Layout;
