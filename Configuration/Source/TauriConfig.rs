//! # TauriConfig: Mountain's Tauri configuration reflected as key rows
//!
//! ## Contract
//!
//! - Declares `Row`, the one record type Rest's `Fact::TauriConfig` collector
//!   and any consumer of the generated `tauriConfig.json` table share.
//! - `MUST` keep the upstream config values out of this file: the rows are
//!   reflected from `Element/Mountain/tauri.conf.json` at build time.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Row` owns the record shape.
//!
//! Because: Rest and Mountain's consumers need the same config facts, and a
//! shared record type keeps the producer and consumer from drifting.

/// The config entry row reflected from Mountain's `tauri.conf.json`.
pub mod Row;
