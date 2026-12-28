//! # Common::URI: URI policy owners shared by every Element
//!
//! ## Contract
//!
//! - `Scheme`: the one authored URI-scheme registry with authority/path rules,
//!   handler ownership, capabilities and origin policy.
//! - `MUST NOT` define concrete handlers here; consumers validate and route
//!   through `Scheme`.
//!
//! ## Limits
//!
//! - Declaration router only; each child owns its contract.

#[path = "URI/Scheme.rs"]
pub mod Scheme;
