//! # Common::Terminal::DefaultStep: one ordered platform-default resolution step
//!
//! ## Contract
//!
//! - `Row`: one ordered step of `PlatformDefaultProfile` for Windows or Unix:
//!   `Environment` (consult an environment variable), `Path` (probe an
//!   executable on `PATH`), `Absolute` (check an absolute file) or `Fallback`
//!   (the last-resort profile).
//! - `Kind`: `Environment`, `Path`, `Absolute` or `Fallback`.
//! - `Value`: the environment key (`Environment`), executable name (`Path`),
//!   absolute path (`Absolute`) or fallback executable (`Fallback`).
//! - `Profile`: the profile row the step resolves to; empty only for the Unix
//!   `SHELL` environment step whose result name comes from the value's file
//!   name.
//! - `Name`: the resolved profile name.
//!
//! ## Limits
//!
//! - `Table::DefaultStep::DefaultStepsFor::Fn` excludes `Fallback` rows;
//!   `Table::DefaultStep::FallbackFor::Fn` returns the platform's fallback row.

/// One ordered platform-default resolution step.
#[derive(Clone, Copy, Debug)]
pub struct Row {
	/// Platform the step applies to (`Windows` or `Unix`).
	pub Platform: super::Platform::TerminalPlatformEnumType,

	/// Zero-based step order within the platform.
	pub Order: u8,

	/// Step kind.
	pub Kind: Kind,

	/// Environment key, executable name, absolute path or fallback executable.
	pub Value: &'static str,

	/// Profile row name (`""` for the Unix `SHELL` step).
	pub Profile: &'static str,

	/// Resolved profile name (`""` for the Unix `SHELL` step).
	pub Name: &'static str,

	/// Upstream citation.
	pub Upstream: &'static str,
}

/// Kind of a platform-default resolution step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
	/// Consult an environment variable (`COMSPEC` or `SHELL`).
	Environment,

	/// Probe an executable on `PATH`.
	Path,

	/// Check an absolute file path.
	Absolute,

	/// Last-resort profile when every earlier step fails.
	Fallback,
}
