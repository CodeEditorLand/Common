//! # Surface::Identity: the surface id grammar and validator
//!
//! ## Contract
//!
//! - `Kind::Enum`: the six surface families - `VSCodeAPI`, `ExtHostRPC`,
//!   `MainThreadRPC`, `Node`, `VSCode` and `Other`.
//! - `Classify::Classify::Fn(<Surface>) -> Kind::Enum`: selects the family by
//!   prefix.
//! - `Classify::Check::Fn(<Surface>) -> Result<Kind::Enum, String>`: validates
//!   the grammar `VSCodeAPI/<namespace>/<member>`,
//!   `ExtHostRPC/<Shape>[/$<method>]`, `MainThreadRPC/<Shape>[/$<method>]`,
//!   `Node/<builtin>`, `VSCode/<module-path>/<Symbol>/<member>` or `Other`.
//! - `Classify::Valid::Fn(<Surface>) -> bool`: `Classify::Check::Fn` collapsed
//!   to a boolean.
//! - Constructors `Build::VSCodeAPI::Fn`, `Build::ExtHostRPC::Fn`,
//!   `Build::MainThreadRPC::Fn`, `Build::Node::Fn` and `Build::VSCode::Fn`
//!   build the canonical id for each family.
//! - `Kind::As_Str`: stable lowercase label for reports.
//! - `MUST` accept the shape-level `ExtHostRPC/<Shape>` and
//!   `MainThreadRPC/<Shape>` handler surfaces beside the method-level form.
//! - Refuses an empty id, a malformed known-prefix id and an `Other` id with
//!   whitespace or control characters (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not resolve a shape, method or module path against upstream VS Code;
//!   it validates the shape of the id only.
//! - `Other` is a catch-all and does not prove the id names a real surface.
//!
//! Because: Mountain keys rows by surface id and Maintain emits them; one
//! grammar keeps the prefix and segment spelling identical.

/// The surface id family selected by the id's prefix.
pub mod Kind;

/// Surface family classification and validation entry points.
pub mod Classify;

/// Canonical surface-id constructors.
pub mod Build;

/// Segment validation helpers and the RPC builder.
pub mod Validate;
