//! # Common::Terminal: the one typed terminal-profile, shell, environment, OSC, PTY and persistence registry
//!
//! ## Contract
//!
//! - `Shell`, `Profile`, `DefaultStep`, `Environment`, `OSC`, `PTY` and
//!   `Persistence` declare the terminal facts Land consumes from the pinned
//!   upstream VS Code sources
//!   (`Dependency/Microsoft/Dependency/Editor/src/vs/...`) and from Land's own
//!   terminal behavior. Every row cites its upstream file and symbol identity
//!   (enum/member, function or setting key), never a line number.
//! - `Table::Shell::Rows::Const`, `Table::Profile::Rows::Const`,
//!   `Table::DefaultStep::Rows::Const`, `Table::Environment::Rows::Const`,
//!   `Table::OSC::Rows::Const`, `Table::PTY::Rows::Const` and
//!   `Table::Persistence::Rows::Const` are the only declarations of shell
//!   families, profile names, platform-default resolution order, terminal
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
//!   thin adapters over `Resolve`, Mountain's
//!   `ImplTerminalProvider::Lifecycle::CreateTerminal` calls `Environment::Merge`,
//!   and TypeScript consumers read the generated
//!   `Element/Common/TypeScript/Generated/TerminalRegistry.ts` projection.
//! - Shell families: `vs/platform/terminal/common/terminal.ts`
//!   (`PosixShellType`, `WindowsShellType`, `GeneralShellType`).
//! - Vanilla shell type numbers: `vs/workbench/api/common/extHostTypes.ts`
//!   (`TerminalShellType`).
//! - Auto-detected profiles: `vs/platform/terminal/node/terminalProfiles.ts`
//!   (`detectAvailableProfiles`, `detectAvailableWindowsProfiles`,
//!   `detectAvailableUnixProfiles`, `getWslProfiles`, `getLoginShells`).
//! - Shell integration args/env:
//!   `vs/platform/terminal/node/terminalEnvironment.ts`
//!   (`getShellIntegrationInjection`, `addEnvMixinPathPrefix`).
//! - Terminal identity environment:
//!   `vs/workbench/contrib/terminal/common/terminalEnvironment.ts`
//!   (`addTerminalEnvironmentKeys`).
//! - OSC shell-integration sequences:
//!   `vs/platform/terminal/common/xterm/shellIntegrationAddon.ts`
//!   (`FinalTermOscPt`, `VSCodeOscPt`, `ITermOscPt`, `ShellIntegrationAddon`).
//! - PTY backends: `vs/platform/terminal/node/terminalProcess.ts`
//!   (`TerminalProcess`).
//! - Persistence settings:
//!   `vs/workbench/contrib/terminal/common/terminalConfiguration.ts`
//!   (`terminalConfiguration`),
//!   `vs/platform/terminal/common/terminalPlatformConfiguration.ts`
//!   (`terminalPlatformConfiguration`).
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

pub mod DefaultStep;

pub mod Environment;

pub mod OSC;

pub mod Persistence;

pub mod Platform;

pub mod Profile;

pub mod PTY;

pub mod Resolve;

pub mod Shell;

pub mod Table;

/// Terminal registry validation and resolution/env-merge tests.
#[cfg(test)]
pub mod Test;

pub mod Validate;
