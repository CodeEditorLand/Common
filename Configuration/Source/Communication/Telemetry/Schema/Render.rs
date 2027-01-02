//! # Telemetry::Schema::Render: pure renderers for the generated Rust and TypeScript telemetry projections
//!
//! ## Contract
//!
//! - `Rust::Fn() -> String`: renders the generated Rust
//!   `Common::Generated::TelemetrySchema` projection.
//! - `TypeScript::Fn() -> String`: renders the generated TypeScript
//!   telemetry-schema projection.
//! - `TypeScriptConstants::Fn() -> String`: renders the compact generated
//!   TypeScript event and property constants projection.
//! - `Pack`, `Packed`, `Intern` and `MarkRow`: private row packing helpers;
//!   `Writer`: private Rust and TypeScript projection text writers.
//!
//! ## Limits
//!
//! - Pure rendering only: no I/O, no clock, no serialization crate; string
//!   literals escape through `Hosted::Escape::Rust::Fn`, and the build script
//!   owns writing the projections.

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

/// private Rust and TypeScript projection text writers
#[path = "Render/Writer.rs"]
mod Writer;
