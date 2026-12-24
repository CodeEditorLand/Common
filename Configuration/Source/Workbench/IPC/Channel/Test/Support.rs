//! # IPC::Channel::Test::Support: shared channel-test fixtures

/// The one property whose TypeScript spelling differs from the Rust variant
/// while binding the same wire. Declared, never inferred.
#[path = "Support/Aliases.rs"]
pub mod Aliases;

/// The declaration as `(Variant, Wire)` pairs, in source order.
#[path = "Support/Declared.rs"]
pub mod Declared;
