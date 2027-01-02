//! # Telemetry::Configuration::Defaults: the shared telemetry environment keys, local endpoint and generated TS vocabulary
//!
//! ## Contract
//!
//! - `Default_Pipe`: the one local OTLP/HTTP collector endpoint the Rust and
//!   TypeScript hosts fall back to when `Pipe` is unset or empty.
//! - `Render_TypeScript`: project the shared telemetry vocabulary and
//!   `Default_Pipe` into the generated Common TypeScript helper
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
pub const Default_Pipe: &str = "http://127.0.0.1:4318";

/// Render the generated Common TypeScript telemetry vocabulary/default helper.
pub fn Render_TypeScript() -> String {
	const Header: &str = r#"/**
 * # Common/Generated/TelemetryConfiguration: generated telemetry environment vocabulary and local endpoint
 *
 * @module Generated/TelemetryConfiguration
 *
 * ## Contract
 *
 * - Projected from `Element/Common/Configuration/Source/Communication/Telemetry/Configuration/Defaults.rs` by `Common Build`; do not edit by hand.
 * - The key names come from the Hosted environment registry; `DefaultPipe` is the one local OTLP/HTTP endpoint every Rust and TypeScript host falls back to.
 */

"#;

	let Sections = vec![
		Section::Text(Header),
		Section::Const(
			"CaptureKey",
			true,
			None,
			None,
			Value::String(Hosted::Environment::Typed::Capture.to_string()),
		),
		Section::Const(
			"EmitKey",
			true,
			None,
			None,
			Value::String(Hosted::Environment::Typed::Emit.to_string()),
		),
		Section::Const(
			"PipeKey",
			true,
			None,
			None,
			Value::String(Hosted::Environment::Typed::Pipe.to_string()),
		),
		Section::Const(
			"NodeEnvironmentKey",
			true,
			None,
			None,
			Value::String(Hosted::Environment::Typed::NODE_ENV.to_string()),
		),
		Section::Const(
			"OpenTelemetryEndpointKey",
			true,
			None,
			None,
			Value::String(Hosted::Environment::Typed::OTEL_EXPORTER_OTLP_ENDPOINT.to_string()),
		),
		Section::Const(
			"DefaultPipe",
			true,
			None,
			None,
			Value::String(Default_Pipe.to_string()),
		),
	];

	Module::Fn(Sections).expect("Telemetry Configuration TypeScript constants module renders")
}

use Syntactic::TypeScript::{
	Emit::{Module, Section},
	Model::Value::ModelValueEnum as Value,
};
