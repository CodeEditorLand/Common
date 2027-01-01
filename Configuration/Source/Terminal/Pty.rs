//! # Common::Terminal::PTY: one PTY backend registry row
//!
//! ## Contract
//!
//! - `Row`: one PTY backend: Land's in-process `portable-pty` backend, upstream
//!   VS Code's `node-pty` pty host, Windows `conpty` and the removed `winpty`
//!   backend, with status, platforms, owner, spawn mechanism and upstream
//!   citation.
//! - `Status`: `Implemented` (Land uses it), `UpstreamOnly` (upstream fact not
//!   used by Land) or `Removed` (upstream removed it).
//!
//! ## Limits
//!
//! - Records backend ownership only; spawning and PTY I/O stay in
//!   `Mountain/TerminalProvider`.

/// One PTY backend registry row.
#[derive(Clone, Copy, Debug)]
pub struct Row {
	/// Backend id.
	pub ID: &'static str,

	/// Generated Rust constant suffix (`PTY_<Symbol>`).
	pub Symbol: &'static str,

	/// Whether Land implements the backend.
	pub Status: Status,

	/// Platform the backend applies to.
	pub Platforms: super::Platform::TerminalPlatformEnumType,

	/// Owning component.
	pub Owner: &'static str,

	/// Spawn mechanism.
	pub Spawn: &'static str,

	/// Upstream or Land citation.
	pub Upstream: &'static str,
}

/// Backend implementation status.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
	/// Land implements the backend.
	Implemented,

	/// Upstream fact only.
	UpstreamOnly,

	/// Upstream removed the backend.
	Removed,
}
