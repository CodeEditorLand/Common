//! # Telemetry::Allowed: the compile-time and runtime gates
//!
//! `cfg!(debug_assertions)` strips both pipes from release builds; `Capture` is
//! the master kill, `Report` / `Emit` are the per-pipe toggles. The settings
//! are read once and cached, so a hot-path check is one atomic load.
//!
//! Schema index: `Allowed` declares the `Allowed` relation and its children.

/// The cached configuration, read once per process.
pub mod Cached;

/// The OTLP pipe gate.
pub mod OTLP;

/// The PostHog pipe gate.
pub mod PostHog;
