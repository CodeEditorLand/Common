//! # Telemetry::Configuration::Defaults: shared telemetry environment keys, local endpoint and generated TS vocabulary
//!
//! ## Contract
//!
//! - `Default_Pipe::Const`: the one local OTLP/HTTP collector endpoint the Rust and
//!   TypeScript hosts fall back to when `Pipe` is unset or empty.
//! - `Render_TypeScript::Fn`: project the shared telemetry vocabulary and
//!   `Default_Pipe::Const` into the generated Common TypeScript helper
//!   `Element/Common/TypeScript/Generated/TelemetryConfiguration.ts`; the
//!   Hosted environment registry owns the key names and this module owns the
//!   endpoint default. The module is composed through `Syntactic::TypeScript::Emit::Module`
//!   and printed by OXC.
//!
//! ## Limits
//!
//! - Does not parse telemetry switches or define host policy; the handwritten
//!   `Common/TypeScript/Function/TelemetryConfiguration.ts` leaf owns policy
//!   parsing and re-exports these generated constants.

/// The local OTLP/HTTP collector endpoint used when `Pipe` is unset or empty.
#[path = "Defaults/Default_Pipe.rs"]
pub mod Default_Pipe;

/// Render the generated Common TypeScript telemetry vocabulary/default helper.
#[path = "Defaults/Render_TypeScript.rs"]
pub mod Render_TypeScript;
