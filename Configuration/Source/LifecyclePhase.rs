//! # LifecyclePhase: VS Code's lifecycle phases reflected as rows
//!
//! ## Contract
//!
//! - Declares `Row`, the one record type Rest's `Fact::LifecyclePhase`
//!   collector and any consumer of `Generated/Facts/lifecyclePhase.json` share.
//! - `MUST` keep the upstream phase values out of this file: the rows are
//!   reflected from VS Code's `LifecyclePhase` enum at build time.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Row` owns the record shape.
//!
//! Because: Rest and Mountain both need the same lifecycle phase facts, and a
//! shared record type keeps the producer and consumer from drifting.

/// The lifecycle phase row reflected from VS Code's `LifecyclePhase` enum.
pub mod Row;
