//! # Common::Boundary::Rule: the forbidden-artifact and dependency policy
//!
//! ## Contract
//!
//! - `ForbiddenTokens::Const`: research/driver artifacts the product plane must
//!   never reference (`Keys.json`, `Keys.rs`, `Research/`, `Policy.json`,
//!   `Schema.json`, `Dictionary.json`, `Protocol.json`, `Shortcuts.json`).
//! - `TokenExceptions::Const` / `TokenAllowed::Fn(File, Token)`: product-owned
//!   writers that legitimately name one forbidden artifact: Rest's
//!   `Configuration/Source/Schema.rs` owns the schema model, and Mountain's
//!   `Configuration/Source/Library.rs` includes the Maintain FactKeys generated
//!   `Configuration/Generated/Fact/Keys.rs` table. Only those pairs are
//!   allowed; every other reference stays forbidden.
//! - `ForbiddenDeps::Const`: research/driver crates a product Element must
//!   never depend on (`Water`, `Schema`, `Policy`, `Extension`, `Harness`,
//!   `Oracle`, `Shock`, `Coverage`, `Parity`, `Reverse`, `Flow`, `Addon`,
//!   `Script`, `Compile`, `Keys`, `Research`, `Driver`).
//! - `MUST NOT` read a source key to decide.

/// Research/driver artifacts the product plane must never reference.
pub mod ForbiddenTokens;

/// Product-owned writers that legitimately name one forbidden artifact.
pub mod TokenExceptions;

/// Whether a root-relative file may name one forbidden artifact.
pub mod TokenAllowed;

/// Research/driver crates the product build must never depend on.
pub mod ForbiddenDeps;
