//! # Probe: the optional-probe and tool-state decisions
//!
//! ## Contract
//!
//! - Declares `Benign` (the slash-based path substrings an `ENOENT` probe on
//!   which is benign noise, matched after normalising the incoming path to
//!   `/`), `Ignore` (the default ignored-path patterns Air's watcher and
//!   scanner read), `ToolState` (the home-relative third-party tool state roots
//!   a read or stat may touch), `ToolInstall` (the tool install-root rows
//!   Mountain's NodeResolver probes) and `Terminal` (the terminal shell and
//!   profile policy tables Mountain's terminal handlers read).
//! - `MUST` be the one owner of those decisions; Mountain's
//!   `IPC::DevLog::IsBenignEnoent` and `Environment::Utility::PathSecurity`
//!   read them, never re-list (mechanism: both consumers iterate these tables).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Benign` and `ToolState` own the
//!   rows.
//!
//! Because: these are Land's policy decisions about which editor probes and
//! which other tools' state are safe; one shared table keeps every Element's
//! copy from drifting.

/// The optional-probe substrings an `ENOENT` on is benign noise.
pub mod Benign;

/// The executable-relative bundled extension roots.
pub mod Bundle;

pub mod Ignore;

/// The read-only POSIX OS-info files extensions probe.
pub mod OSInfo;

/// The home-relative application-support roots.
pub mod Root;

/// The platform-conventional scratch roots.
pub mod Scratch;

/// The bundled build-output path-segment patterns.
pub mod Segment;

/// The tool install-root rows Mountain's NodeResolver probes.
pub mod ToolInstall;

/// The home-relative third-party tool state roots a read or stat may touch.
pub mod ToolState;

/// The extension scanner deny/test tables, built-in scan paths and env keys.
pub mod ExtensionScan;

/// The DebugServer environment surface, mode aliases and default ports.
pub mod DebugServer;

pub mod Diagnostics;

pub mod Gallery;

pub mod Terminal;

pub mod VSIX;
