//! # Common::Probe::DebugServer: the DebugServer environment surface
//!
//! ## Contract
//!
//! - `Mode`: `Off`, `Mountain`, `Cocoon` or `Both`.
//! - `Mode() -> Mode`: parse the `DebugServer` variable: `mountain`/`m`/
//!   `native`/`rust` -> `Mountain`, `cocoon`/`c`/`eh`/`extension-host`/`node`
//!   -> `Cocoon`, `both`/`all`/`dual` -> `Both`, legacy `1`/`true`/`on`/`yes`
//!   -> `Mountain`; unset, `0`, `false`, `off`, `no` or any unknown value ->
//!   `Off`.
//! - `Active() -> bool`: `true` when the `DebugServer` variable is set to a
//!   non-empty value other than `0` (the startup log gate).
//! - `MountainPort() -> u16`: `DebugServerPortMountain`, then
//!   `DebugServerPort`, default `DefaultPortMountain` (9933).
//! - `CocoonPort() -> u16`: `DebugServerPortCocoon`, default
//!   `DefaultPortCocoon` (9934).
//! - `MountainEnabled(Mode)`, `CocoonEnabled(Mode)`: which layers the mode
//!   includes.
//! - `MUST` every variable name and default port be a constant here; consumers
//!   never repeat the literals (mechanism: `Variable` constants).
//!
//! ## Limits
//!
//! - Does not bind a listener or validate a port range: a port that does not
//!   parse falls back to the default.
//!
//! Because: `WebkitServer` parsed the mode and ports while `AppLifecycle`
//! re-read the same variables and defaults for its log line; one owner keeps
//! the aliases and ports from drifting.

/// The environment variable that selects the debug-server layers.
pub const Variable:&str = "DebugServer";

/// The Mountain-specific port override variable.
pub const PortMountainVariable:&str = "DebugServerPortMountain";

/// The shared Mountain port fallback variable.
pub const PortVariable:&str = "DebugServerPort";

/// The Cocoon proxy port variable.
pub const PortCocoonVariable:&str = "DebugServerPortCocoon";

/// The Mountain listener port when neither variable is set.
pub const DefaultPortMountain:u16 = 9933;

/// The Cocoon proxy port when the variable is not set.
pub const DefaultPortCocoon:u16 = 9934;

/// The debug-server layers selected by `DebugServer`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
	/// No layer.
	Off,

	/// Mountain layer only.
	Mountain,

	/// Cocoon layer only.
	Cocoon,

	/// Both layers.
	Both,
}

/// Parse the `DebugServer` variable into a `Mode`, defaulting to `Off`.
pub fn Mode() -> Mode {
	match std::env::var(Variable).ok().as_deref().map(str::trim) {
		None | Some("") | Some("0") | Some("false") | Some("off")
		| Some("no") => Mode::Off,

		Some(Value) => {
			let Value = Value.to_ascii_lowercase();

			match Value.as_str() {
				"mountain" | "m" | "native" | "rust" => Mode::Mountain,

				"cocoon" | "c" | "eh" | "extension-host" | "node" => {
					Mode::Cocoon
				},

				"both" | "all" | "dual" => Mode::Both,

				// Legacy compat: 1/true/on enables Mountain-only.
				"1" | "true" | "on" | "yes" => Mode::Mountain,

				_ => Mode::Off,
			}
		},
	}
}

/// Whether the `DebugServer` variable asks for any layer at all.
pub fn Active() -> bool {
	std::env::var(Variable)
		.map(|Value| Value != "0" && !Value.is_empty())
		.unwrap_or(false)
}

/// Whether the mode includes the Mountain layer.
pub fn MountainEnabled(Value:Mode) -> bool {
	matches!(Value, Mode::Mountain | Mode::Both)
}

/// Whether the mode includes the Cocoon layer.
pub fn CocoonEnabled(Value:Mode) -> bool {
	matches!(Value, Mode::Cocoon | Mode::Both)
}

/// The Mountain listener port: `DebugServerPortMountain`, then
/// `DebugServerPort`, default `DefaultPortMountain`.
pub fn MountainPort() -> u16 {
	std::env::var(PortMountainVariable)
		.or_else(|_| std::env::var(PortVariable))
		.ok()
		.and_then(|Port| Port.parse().ok())
		.unwrap_or(DefaultPortMountain)
}

/// The Cocoon proxy port: `DebugServerPortCocoon`, default `DefaultPortCocoon`.
pub fn CocoonPort() -> u16 {
	std::env::var(PortCocoonVariable)
		.ok()
		.and_then(|Port| Port.parse().ok())
		.unwrap_or(DefaultPortCocoon)
}
