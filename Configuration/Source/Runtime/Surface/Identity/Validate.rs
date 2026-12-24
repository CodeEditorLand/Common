//! # Surface::Identity::Validate: segment validation helpers and the RPC builder

/// Validates the shape and optional method segments of an RPC surface.
pub mod Check_RPC;

/// Validates the module-path, symbol and member segments of a `VSCode/` id.
pub mod Check_VSCode;

/// Whether `Segment` is an ASCII identifier (letter or `_`, then alphanumerics
/// or `_`).
pub mod Identifier;

/// Whether `Segment` is a non-empty module-path segment that is neither `.`
/// nor `..` and contains no whitespace or control characters.
pub mod Safe_Path_Segment;

/// Builds an RPC family id with an optional `$<method>` segment.
pub mod RPC;
