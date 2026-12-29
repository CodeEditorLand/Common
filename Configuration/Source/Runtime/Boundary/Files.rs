//! # Common::Boundary::Files: recursive file collectors shared by the boundary gates
//!
//! ## Contract
//!
//! - `Rust_Files::Fn(Directory, Out)`: appends every `*.rs` under `Directory`
//!   in sorted path order.
//! - `Named_Files::Fn(Directory, Names, Out)`: appends files under `Directory`
//!   whose file name is one of `Names`, reporting `/`-normalised paths so a
//!   report row is identical on every OS.
//! - `Research_Files::Fn(Root, Out)`: appends research-named files
//!   (`Keys.json`, `Keys.rs`) under `Root`'s `Configuration` and `Source`
//!   trees, excluding product source modules and product-owned allowed paths.

/// Collects every `*.rs` under `Directory`, sorted.
pub mod Rust_Files;

/// Collects files under `Directory` whose file name is one of `Names`.
pub mod Named_Files;

/// Collects research-named files under the product trees.
pub mod Research_Files;

/// Normalises path separators to `/` so report rows are identical on every OS.
pub mod Slash;
