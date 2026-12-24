//! # Probe::ExtensionScan::Path::Legacy: legacy extension root paths
//!
//! ## Contract
//!
//! - Declares the `Legacy` child of `Path`: `LegacyUserRoot`; read from
//!   `Path/LegacyUserRoot.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaf owns the value.

/// Legacy pre-FIDDEE user root under `$HOME`.
#[path = "LegacyUserRoot.rs"]
pub mod LegacyUserRoot;
