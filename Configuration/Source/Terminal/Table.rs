//! # Common::Terminal::Table: the authored terminal registry rows and lookups
//!
//! ## Contract
//!
//! - `Shell::Rows::Const`: the 21 upstream shell families (`PosixShellType`,
//!   `WindowsShellType`, `GeneralShellType`) with their vanilla
//!   `TerminalShellType` values, Land aliases/candidates, integration recipes
//!   and upstream citations.
//! - `Profile::Rows::Const`: the 12 named profile presets from upstream
//!   auto-detection (`PowerShell`, `Windows PowerShell`, `Command Prompt`,
//!   `Git Bash`, `Cygwin`, `bash (MSYS2)`, `Cmder`, `WSL`, `bash`, `zsh`,
//!   `fish`, `sh`).
//! - `DefaultStep::Rows::Const`: the ordered platform-default steps for Windows
//!   and Unix plus their fallback rows.
//! - `Environment::Rows::Const`: terminal environment keys/prefixes and merge
//!   layers.
//! - `OSC::Rows::Const`: the 23 upstream OSC shell-integration sequences
//!   (`133`, `633`, `1337`, `7`, `9`) with Land's `EnvJSON` compatibility
//!   code.
//! - `PTY::Rows::Const`: the `portable-pty`, `node-pty`, `conpty` and removed
//!   `winpty` backends.
//! - `Persistence::Rows::Const`: the terminal persistence/settings keys; the
//!   `terminal:layoutInfo` storage row names `Common::IPC::Channel` as owner
//!   and carries no duplicate literal.
//! - Lookups (`Shell::ShellOfID::Fn`, `Shell::ShellOfAlias::Fn`,
//!   `Profile::ProfileOfName::Fn`, `DefaultStep::DefaultStepsFor::Fn`,
//!   `DefaultStep::FallbackFor::Fn`, `Environment::EnvironmentOfSymbol::Fn`,
//!   `OSC::OSCOf::Fn`, `OSC::OSCOfSymbol::Fn`, `PTY::PTYOfID::Fn`,
//!   `Persistence::PersistenceOfID::Fn`, `Persistence::PersistenceOfKey::Fn`)
//!   are linear scans over the static rows; `Validate::Table` pins uniqueness.
//!
//! ## Limits
//!
//! - Static compile-time data only; no host probing or configuration reads.

/// shell-family rows and lookups
pub mod Shell;

/// profile rows and lookup
pub mod Profile;

/// platform-default step rows and lookups
pub mod DefaultStep;

/// environment rows and lookup
pub mod Environment;

/// OSC handler rows and lookups
pub mod OSC;

/// PTY backend rows and lookup
pub mod PTY;

/// persistence rows and lookups
pub mod Persistence;
