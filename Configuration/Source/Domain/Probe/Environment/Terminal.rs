//! # Common::Probe::Terminal: the terminal shell and profile policy tables
//!
//! ## Contract
//!
//! - `Command::ComSpecVariable::Const`, `Command::TerminalVariable::Const`,
//!   `Command::ShellVariable::Const`: the environment variables naming the
//!   Windows external terminal, the Linux external terminal and the Unix
//!   default shell.
//! - `Command::DefaultWindowsCommand::Const`,
//!   `Command::DefaultLinuxCommand::Const`, `Mac::ITermApp::Const`,
//!   `Mac::TerminalApp::Const`, `Mac::ITermProbes::Const`: the
//!   external-terminal fallbacks and macOS bundle names and `/Applications`
//!   probe paths.
//! - `Unix::UnixShells::Const`: the Unix profile discovery paths in probe
//!   order; `Unix::UnixFallbackShells::Const` and
//!   `Unix::UnixShellFallback::Const`: the default-shell search order and final
//!   fallback; `Unix::ShellsFile::Const`: the `/etc/shells` path.
//! - `WindowsRows::WindowsShells::Const:&
//!   [WindowsShape::WindowsShell::WindowsShapeWindowsShell]`: the Windows
//!   profile rows (name, env root, path suffix, args) in probe order;
//!   `WindowsPath::WindowsPath::Fn(Row)` resolves a row's path with each root's
//!   env fallback,
//!   `WindowsPath::WindowsPath::Fn::WindowsPathWithFallback::Fn(Row, Fallback)`
//!   resolves it with a caller-supplied fallback.
//! - `MUST` every terminal handler read these tables, never re-list a shell
//!   path, bundle name or environment variable (mechanism: constants and
//!   `WindowsRows::WindowsShells::Const`).
//!
//! ## Limits
//!
//! - Does not check existence or executability; handlers probe the paths.
//! - Upstream VS Code shell/profile knowledge; candidate for a Rest fact later,
//!   owned here until then.
//!
//! Because: Mountain's ExternalTerminal and LocalPTY handlers carried these
//! literals by hand; one shared table keeps their copies from drifting.

/// external-terminal command variables and defaults
pub mod Command;

/// macOS terminal bundle names and probe paths
pub mod Mac;

/// Unix shell discovery paths and fallback order
pub mod Unix;

/// Windows root environment variables and fallbacks
pub mod WindowsEnv;

/// Windows shell root enum and profile row shape
pub mod WindowsShape;

/// Windows shell profile display names
pub mod WindowsNames;

/// Windows shell profile rows and their ordered table
pub mod WindowsRows;

/// Windows shell path resolution helpers
pub mod WindowsPath;
