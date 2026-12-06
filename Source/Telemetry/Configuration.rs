//! # Telemetry::Configuration: the runtime telemetry settings
//!
//! Runtime read of `.env.Land.PostHog`. Sidecars don't have their own
//! `build.rs` env-bake (Mountain does, for compile-time tree-shake) - they
//! read at boot via `std::env::var`. Mountain's `HydrateRuntimeEnvironment::Fn`
//! populates these into the spawned process's env so sidecars launched as
//! Mountain children pick them up automatically.
//!
//! Exports: `Struct`.

/// Runtime telemetry configuration loaded from environment variables.
///
/// # Fields
/// * `Key` - PostHog API key (from `Authorize` env var).
/// * `Host` - PostHog host URL (from `Beam` env var; default `https://eu.i.posthog.com`).
/// * `Brand` - Brand identifier (from `Brand` env var).
/// * `Report` - Whether PostHog reporting is enabled (from `Report` env var).
/// * `Capture` - Master telemetry capture toggle (from `Capture` env var).
/// * `Pipe` - OTLP exporter endpoint (from `Pipe` env var; default `http://127.0.0.1:4318`).
/// * `Emit` - Whether OTLP emission is enabled (from `Emit` env var).
pub struct Struct {
	pub Key:String,

	pub Host:String,

	pub Brand:String,

	pub Report:bool,

	pub Capture:bool,

	pub Pipe:String,

	pub Emit:bool,
}

/// Read the configuration from the process environment.
pub mod Read;
