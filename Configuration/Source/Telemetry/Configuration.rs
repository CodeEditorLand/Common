//! # Telemetry::Configuration: the runtime telemetry settings
//!
//! ## What this is
//!
//! The runtime telemetry settings read from `.env.Land.PostHog`: PostHog key,
//! host, brand, `Report`/`Capture` toggles, OTLP pipe endpoint and `Emit`
//! toggle. Sidecars read them at boot via `std::env::var` (Mountain bakes and
//! populates them into spawned processes).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain data struct; `Configuration::Read`
//!   owns defaults and parsing.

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
