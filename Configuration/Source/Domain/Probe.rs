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

/// benign-probe, ignore, OS-info and scratch path policy tables
pub mod Noise;

/// home-relative roots, segments, tool-state and tool-install tables
pub mod Paths;

/// extension-scanner policy tables and VSIX layout
pub mod Extensions;

/// debug-server, diagnostics and terminal environment policy
pub mod Environment;

pub use Noise::{Benign, Ignore, OSInfo, Scratch};

pub use Paths::{Bundle, Root, Segment, ToolInstall, ToolState};

pub use Extensions::{ExtensionScan, Gallery, VSIX};

pub use Environment::{DebugServer, Diagnostics, Terminal};
