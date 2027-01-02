//! # Telemetry::Schema::Identity: the schema version and owner identifiers
//!
//! ## Contract
//!
//! - `Version::Const`: the schema version stamped into generated projections.
//! - `Owner::Const`: the authored owner path.
//!
//! ## Limits
//!
//! - Literal constants only; no runtime behavior.

/// schema version stamped into generated projections
#[path = "Identity/Version.rs"]
pub mod Version;

/// authored owner of the schema rows
#[path = "Identity/Owner.rs"]
pub mod Owner;
