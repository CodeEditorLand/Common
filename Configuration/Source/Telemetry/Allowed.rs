//! # Telemetry::Allowed: the compile-time and runtime gates
//!
//! ## What this is
//!
//! The telemetry gate declarations: `cfg!(debug_assertions)` strips both pipes
//! from release builds; `Capture` is the master kill and `Report`/`Emit` are
//! per-pipe toggles. Settings are read once and cached so a hot-path check is
//! one atomic load.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Allowed::Cached`,
//!   `Allowed::OTLP` and `Allowed::PostHog` own the gate logic and refusals.
//! Schema index: `Allowed` declares the `Allowed` relation and its children.

/// The cached configuration, read once per process.
pub mod Cached;

/// The OTLP pipe gate.
pub mod OTLP;

/// The PostHog pipe gate.
pub mod PostHog;
