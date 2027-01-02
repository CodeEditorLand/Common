//! # Telemetry::Schema::Render: pure renderers for the generated Rust and TypeScript telemetry projections
//!
//! ## Contract
//!
//! - `Rust::Fn() -> Result<String, String>`: renders the generated Rust
//!   `Common::Generated::TelemetrySchema` projection through `quote!` tokens
//!   formatted by strict `Hosted::Code::Try_Pretty::Fn`; a token parse
//!   failure is returned as `Err` so Common's build script fails the build.
//! - `TypeScript::Fn() -> String`: renders the generated TypeScript
//!   telemetry-schema projection.
//! - `TypeScriptConstants::Fn() -> String`: renders the compact generated
//!   TypeScript event and property constants projection.
//! - `Pack`, `Packed`, `Intern` and `MarkRow`: private row packing helpers.
//!
//! ## Limits
//!
//! - Pure rendering only: no I/O, no clock, no serialization crate; the Rust
//!   projection composes `quote!` tokens with `Hosted::Code::Literal` values
//!   and the build script owns writing the projections.

/// render the generated Rust telemetry-schema projection
#[path = "Render/Rust.rs"]
pub mod Rust;

/// render the generated TypeScript telemetry-schema projection
#[path = "Render/TypeScript.rs"]
pub mod TypeScript;

/// render the compact generated TypeScript event and property constants
/// projection
#[path = "Render/TypeScriptConstants.rs"]
pub mod TypeScriptConstants;

/// private string interning helper for the shared projection pool
#[path = "Render/Intern.rs"]
mod Intern;

/// private synthetic mark row builder for the projection packer
#[path = "Render/MarkRow.rs"]
mod MarkRow;

/// private authored-row packer for the projection columns
#[path = "Render/Pack.rs"]
mod Pack;

/// private packed column shape shared by the renderers
#[path = "Render/Packed.rs"]
mod Packed;
