//! # RouteShell: the Sky shell variants mapped onto Wind's route catalog
//!
//! ## Contract
//!
//! - Declares `Row`, the one record type Rest's `Fact::RouteShell` collector
//!   and any consumer of the generated `routeShell.json` table share.
//! - `MUST` keep the upstream shell mapping out of this file: the rows are
//!   reflected from Sky's `ShellTable` and Wind's `RouteCatalog` at build time.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Row` owns the record shape.
//!
//! Because: Sky and Rest both need the same shell-to-route facts, and a shared
//! record type keeps the producer and consumer from drifting.

/// The shell variant row reflected from Sky's `ShellTable`.
pub mod Row;
