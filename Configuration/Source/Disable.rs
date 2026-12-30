//! # Disable: the authored product-disable policy owner
//!
//! ## Contract
//!
//! - `Policy`: the one authored disable witness selections and retained
//!   suffixes; `Rest::Disable::Witness` and `Rest::Disable::Retained` consume
//!   this owner and `Maintain Codegen Transport` projects its rows into
//!   `SurfaceDescriptor` `DisablePolicy` rows.
//!
//! ## Limits
//!
//! - Policy rows only; no module is blanked or rewritten here.

/// The authored disable selections and retained suffixes.
pub mod Policy;
