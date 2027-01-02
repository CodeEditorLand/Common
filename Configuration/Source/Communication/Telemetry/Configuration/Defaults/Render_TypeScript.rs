//! # Telemetry::Configuration::Defaults::Render_TypeScript: render the generated Common TypeScript telemetry vocabulary/default helper

/// Render the generated Common TypeScript telemetry vocabulary/default helper.
pub fn Fn() -> String {
	const Header: &str = r#"/**
 * # Common/Generated/TelemetryConfiguration: generated telemetry environment vocabulary and local endpoint
 *
 * @module Generated/TelemetryConfiguration
 *
 * ## Contract
 *
 * - Projected from `Element/Common/Configuration/Source/Communication/Telemetry/Configuration/Defaults/Render_TypeScript.rs` by `Common Build`; do not edit by hand.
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
			Value::String(super::Default_Pipe::Const.to_string()),
		),
	];

	Module::Fn(Sections).expect("Telemetry Configuration TypeScript constants module renders")
}

use Syntactic::TypeScript::{
	Emit::{Module, Section},
	Model::Value::ModelValueEnum as Value,
};
