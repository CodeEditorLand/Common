//! # Common::Terminal: the one typed terminal-profile, shell, environment, OSC, PTY and persistence registry
//!
//! ## Contract
//!
//! - `Shell`, `Profile`, `DefaultStep`, `Environment`, `OSC`, `PTY` and
//!   `Persistence` declare the terminal facts Land consumes from the pinned
//!   upstream VS Code sources
//!   (`Dependency/Microsoft/Dependency/Editor/src/vs/...`) and from Land's own
//!   terminal behavior. Every row cites its upstream file and line range.
//! - `Table::Shell::Rows::Const`, `Table::Profile::Rows::Const`,
//!   `Table::DefaultStep::Rows::Const`, `Table::Environment::Rows::Const`,
//!   `Table::OSC::Rows::Const`, `Table::PTY::Rows::Const` and
//!   `Table::Persistence::Rows::Const` are the only declarations of
//!   shell families, profile names, platform-default resolution order, terminal
//!   environment keys, OSC 633/133/1337/7/9 handlers, PTY backends and terminal
//!   persistence keys. `Validate::Table` refuses duplicates, unknown
//!   profile/shell references and malformed rows.
//! - `Resolve` is the one profile-resolution owner: `ShellName`,
//!   `ResolveNamedShell`, `ProfileEntry`, `PlatformDefaultProfile`,
//!   `ResolveDefaultProfile` and `ResolveAutomationProfile` consume the table
//!   and a caller-supplied `Probe` (filesystem/environment access) so tests and
//!   Mountain share one decision path.
//! - `Environment::Merge` is the one terminal environment-merge owner:
//!   inherited filtering (`VSCODE_*`/`ELECTRON_*`), terminal identity keys,
//!   extension collection application, case-fold normalization, `TERM`,
//!   shell-integration environment, `VSCODE_NONCE` and launch overrides run in
//!   the upstream/Land order.
//! - `MUST` keep every consumer on these owners: Mountain's
//!   `Environment::Runtime::Terminal::{Discovery,Profiles,Computation}` are
//!   thin adapters over `Resolve`, Mountain's `ImplTerminalProvider` calls
//!   `Environment::Merge`, and TypeScript consumers read the generated
//!   `Element/Common/TypeScript/Generated/TerminalRegistry.ts` projection.
//!
//! ## Limits
//!
//! - The registry records upstream facts and Land behavior; it does not spawn
//!   shells, probe the host filesystem or read configuration itself. `Resolve`
//!   delegates all host access to `Probe`; Mountain supplies the real probe.
//! - `Environment::Merge` returns the merged map and the launch keys to remove
//!   from the child command; applying them to `portable-pty` remains the
//!   caller's step.
//! - Platform detection is compile-time in Rust (`Hosted::Platform`) and
//!   caller-supplied in TypeScript (`ResolveTerminalPlatform`); the registry
//!   rows carry the platform each row applies to.
//!
//! ## Upstream provenance
//!
//! - Shell families: `vs/platform/terminal/common/terminal.ts:144-172`.
//! - Vanilla shell type numbers:
//!   `vs/workbench/api/common/extHostTypes.ts:861-876`.
//! - Auto-detected profiles:
//!   `vs/platform/terminal/node/terminalProfiles.ts:100-147,411-451`.
//! - Shell integration args/env:
//!   `vs/platform/terminal/node/terminalEnvironment.ts:52-277,315-341`.
//! - Terminal identity environment:
//!   `vs/workbench/contrib/terminal/common/terminalEnvironment.ts:25-73`.
//! - OSC shell-integration sequences:
//!   `vs/platform/terminal/common/xterm/shellIntegrationAddon.ts:39-323`.
//! - PTY backends:
//!   `vs/platform/terminal/node/terminalProcess.ts:23,161-162,257,322`.
//! - Persistence settings:
//!   `vs/workbench/contrib/terminal/common/terminalConfiguration.ts:470-671`,
//!   `vs/platform/terminal/common/terminalPlatformConfiguration.ts:135-228,
//!   390-406,454-477`.

#[path = "Terminal/DefaultStep.rs"]
pub mod DefaultStep;

#[path = "Terminal/Environment.rs"]
pub mod Environment;

#[path = "Terminal/OSC.rs"]
pub mod OSC;

#[path = "Terminal/Persistence.rs"]
pub mod Persistence;

#[path = "Terminal/Platform.rs"]
pub mod Platform;

#[path = "Terminal/Profile.rs"]
pub mod Profile;

#[path = "Terminal/PTY.rs"]
pub mod PTY;

#[path = "Terminal/Resolve.rs"]
pub mod Resolve;

#[path = "Terminal/Shell.rs"]
pub mod Shell;

#[path = "Terminal/Table.rs"]
pub mod Table;

/// Terminal registry validation and resolution/env-merge tests.
#[cfg(test)]
#[path = "Terminal/Test.rs"]
pub mod Test;

#[path = "Terminal/Validate.rs"]
pub mod Validate;
