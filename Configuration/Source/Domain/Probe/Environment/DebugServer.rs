//! # Common::Probe::DebugServer: the DebugServer environment surface
//!
//! ## Contract
//!
//! - `Mode::DebugServerModeEnum`: `Off`, `Mountain`, `Cocoon` or `Both`.
//! - `Mode::Parse::Fn() -> Mode::DebugServerModeEnum`: parse the `DebugServer` variable:
//!   `mountain`/`m`/`native`/`rust` -> `Mountain`,
//!   `cocoon`/`c`/`eh`/`extension-host`/`node` -> `Cocoon`, `both`/`all`/`dual`
//!   -> `Both`, legacy `1`/`true`/`on`/`yes` -> `Mountain`; unset, `0`,
//!   `false`, `off`, `no` or any unknown value -> `Off`.
//! - `Query::Active::Fn() -> bool`: `true` when the `DebugServer` variable is
//!   set to a non-empty value other than `0` (the startup log gate).
//! - `Query::MountainPort::Fn() -> u16`: `DebugServerPortMountain`, then
//!   `DebugServerPort`, default `DefaultPortMountain::Const` (9933).
//! - `Query::CocoonPort::Fn() -> u16`: `DebugServerPortCocoon`, default
//!   `DefaultPortCocoon::Const` (9934).
//! - `Query::MountainEnabled::Fn(Mode)`, `Query::CocoonEnabled::Fn(Mode)`:
//!   which layers the mode includes.
//! - `MUST` every variable name and default port be a constant here; consumers
//!   never repeat the literals (mechanism: `Constants::Variable::Const`).
//! - The flat `DebugServer::*` names (`Variable`, `PortMountainVariable`,
//!   `PortVariable`, `PortCocoonVariable`, `DefaultPortMountain`,
//!   `DefaultPortCocoon`, `Mode`, `Active`, `MountainEnabled`, `CocoonEnabled`,
//!   `MountainPort`, `CocoonPort`) remain as aliases for direct callers; the
//!   `Mode` type lives at `Mode::DebugServerModeEnum`.
//!
//! ## Limits
//!
//! - Does not bind a listener or validate a port range: a port that does not
//!   parse falls back to the default.
//!
//! Because: `WebKitServer` parsed the mode and ports while `AppLifecycle`
//! re-read the same variables and defaults for its log line; one owner keeps
//! the aliases and ports from drifting.

/// The DebugServer variable names and default ports.
pub mod Constants;

/// The debug-server layers selected by `DebugServer`.
pub mod Mode;

/// DebugServer activation, layer and port queries.
pub mod Query;

pub use Constants::{

	DefaultPortCocoon::Const as DefaultPortCocoon,

	DefaultPortMountain::Const as DefaultPortMountain,

	PortCocoonVariable::Const as PortCocoonVariable,

	PortMountainVariable::Const as PortMountainVariable,

	PortVariable::Const as PortVariable,

	Variable::Const as Variable,
};

pub use Mode::Parse::Fn as Mode;

pub use Query::{

	Active::Fn as Active,

	CocoonEnabled::Fn as CocoonEnabled,

	CocoonPort::Fn as CocoonPort,

	MountainEnabled::Fn as MountainEnabled,

	MountainPort::Fn as MountainPort,
};
