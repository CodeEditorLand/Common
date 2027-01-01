//! # Command: the command service contract
//!
//! ## Contract
//!
//! - Declares `Execute`, `Executor`, `GetAll`, `Register` and `Unregister`.
//! - `MUST NOT` open a second dispatch path: every effect in this context
//!   reaches commands through `Executor::CommandExecutor`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Command::Executor` owns the
//!   command contract and its refusals.
//!
//! Schema index: `Command` declares the `Command` namespace and its children.

/// Effect constructor for executing a command by ID.
#[path = "Command/Execute.rs"]
pub mod Execute;

/// Trait for registering, executing, and managing commands.
#[path = "Command/Executor.rs"]
pub mod Executor;

/// Effect constructor for retrieving all registered commands.
#[path = "Command/GetAll.rs"]
pub mod GetAll;

/// Effect constructor for registering a sidecar-implemented command.
#[path = "Command/Register.rs"]
pub mod Register;

/// Effect constructor for unregistering a sidecar-registered command.
#[path = "Command/Unregister.rs"]
pub mod Unregister;
