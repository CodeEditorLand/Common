//! # Common::Boundary::Files: recursive file collectors shared by the boundary gates
//!
//! ## Contract
//!
//! - `Rust_Files::Fn(Dir, Out)`: appends every `*.rs` under `Dir` in sorted
//!   path order.
//! - `Named_Files::Fn(Dir, Names, Out)`: appends files under `Dir` whose file
//!   name is one of `Names`, reporting `/`-normalised paths so a report row is
//!   identical on every OS.

/// Collects every `*.rs` under `Dir`, sorted.
pub mod Rust_Files;

/// Collects files under `Dir` whose file name is one of `Names`.
pub mod Named_Files;

/// Normalises path separators to `/` so report rows are identical on every OS.
pub mod Slash;
