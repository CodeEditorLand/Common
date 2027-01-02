//! # Build::Define::Table: The build-time defines every bundler substitutes, in one table

/// The build-time defines every bundler substitutes, in one table.
pub const Const: &[(&str, &str, &str, &str)] = &[
	// Dev flag and the disposable tracker: dev unless NODE_ENV is production.
	("__DEV__", "NODE_ENV", "production", "Dev"),
	("__TRACK_DISPOSABLES__", "NODE_ENV", "production", "Dev"),
	// The build id the service worker cache names.
	("__INCREMENT__", "NODE_ENV", "production", "Build"),
	// Render layer switch (Sky's Electron/BrowserProxy bootstrap).
	("import.meta.env.Render", "Render", "true", "Env"),
	// Telemetry kill switch and OTLP wiring shared with Mountain / Cocoon.
	("import.meta.env.Capture", "Capture", "true", "Env"),
	// The literal stays because Derive::Define::Extract accepts string literals
	// only; Common::Telemetry::Configuration::Defaults::Default_Pipe::Const owns the endpoint.
	("import.meta.env.Pipe", "Pipe", "http://127.0.0.1:4318", "Env"),
	("import.meta.env.Emit", "Emit", "true", "Env"),
	("import.meta.env.Trace", "Trace", "all", "Env"),
	// Diagnostic flags (`.env.Land.Diagnostics`).
	("import.meta.env.Smoke", "Smoke", "", "Env"),
	("import.meta.env.Disable", "Disable", "", "Env"),
	("import.meta.env.DisableUIFixes", "DisableUIFixes", "", "Env"),
];

use crate::Build::{Dev, Increment};
