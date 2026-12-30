//! # Common::Boundary::Rule: the forbidden-artifact and dependency policy
//!
//! ## Contract
//!
//! - `ForbiddenTokens::Const`: research/driver artifacts the product plane must
//!   never reference (`Keys.json`, `Keys.rs`, `Research/`, `Policy.json`,
//!   `Schema.json`, `Dictionary.json`, `Protocol.json`, `Shortcuts.json`).
//! - `TokenExceptions::Const` / `TokenAllowed::Fn(File, Token)`: product-owned
//!   sites that legitimately name one forbidden artifact: Rest's
//!   `Configuration/Source/Schema/Operation/Fn_With_Model.rs` writes
//!   `Schema.json`, and Mountain's `Configuration/Source/Library.rs` includes
//!   the Maintain FactKeys generated `Configuration/Generated/Fact/Keys.rs`
//!   table. Only those pairs are allowed; every other reference stays
//!   forbidden.
//! - `ForbiddenDeps::Const`: research/driver crates a product Element must
//!   never depend on (`Water`, `Schema`, `Policy`, `Extension`, `Harness`,
//!   `Oracle`, `Shock`, `Coverage`, `Parity`, `Reverse`, `Flow`, `Addon`,
//!   `Script`, `Compile`, `Keys`, `Research`, `Driver`); `Water` is a retired
//!   research archive excluded from the root Cargo workspace and stays in the
//!   forbidden list.
//! - `FacadeRoots::Const` / `FacadeExceptions::Const` / `FacadeRoot::Fn(Line)`
//!   / `FacadeAllowed::Fn(File, Root)`: a cross-plane `pub use` facade (leading
//!   `::` or an external crate root) is refused unless its `(file, root)` pair
//!   is explicitly allowlisted; local one-item-per-file barrel re-exports are
//!   allowed.
//! - `MUST NOT` read a source key to decide.

/// Research/driver artifacts the product plane must never reference.
pub mod ForbiddenTokens;

/// Product-owned sites that legitimately name one forbidden artifact.
pub mod TokenExceptions;

/// Whether a root-relative file may name one forbidden artifact.
pub mod TokenAllowed;

/// Research/driver crates the product build must never depend on.
pub mod ForbiddenDeps;

/// External crate roots that mark a cross-plane `pub use` facade.
pub mod FacadeRoots;

/// Legitimate cross-crate re-exports.
pub mod FacadeExceptions;

/// Whether a root-relative file may re-export one external crate root.
pub mod FacadeAllowed;

/// External crate root of a cross-plane `pub use` line.
pub mod FacadeRoot;
