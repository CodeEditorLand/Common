//! # Telemetry::Schema::Render::TypeScript: render the generated TypeScript telemetry-schema projection
//!
//! ## Contract
//!
//! - `Fn() -> String`: renders the main generated TypeScript telemetry-schema
//!   projection.
//!
//! ## Limits
//!
//! - Pure rendering only; Common's build script owns writing the file.

/// Render the TypeScript telemetry schema projection.
pub fn Fn() -> String { super::TypeScriptConstants::Fn() }
