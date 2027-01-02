//! # Transport::Policy::Identity: the policy schema, version and owner identifiers
//!
//! ## Contract
//!
//! - `Schema::Const`: the schema identifier stamped into both projections.
//! - `Version::Const`: the projection version.
//! - `Owner::Const`: the authored owner path.
//!
//! ## Limits
//!
//! - Literal constants only; no runtime behavior.

/// schema identifier stamped into both projections
#[path = "Identity/Schema.rs"]
pub mod Schema;

/// projection version
#[path = "Identity/Version.rs"]
pub mod Version;

/// authored owner of the policy table
#[path = "Identity/Owner.rs"]
pub mod Owner;
