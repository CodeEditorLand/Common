//! # Agent: the agent and prompt directories VS Code probes
//!
//! ## Contract
//!
//! - Declares `Directory`, the one table of agent and prompt directories Land
//!   creates at startup and recognises as benign `ENOENT` probes.
//! - `MUST` consumers read `Directory::Table`, never re-list a path (mechanism:
//!   Mountain's `Binary::Main::AppLifecycle` and `IPC::DevLog::IsBenignEnoent`
//!   both iterate the table).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Directory` owns the rows and the
//!   toggle test.
//!
//! Because: the same `.claude/agents` and `.copilot/agents` paths were hand
//! written in two Mountain modules; one table keeps them from drifting and
//! lets each row be switched off with one environment variable.

/// The agent and prompt directories VS Code probes.
pub mod Directory;
