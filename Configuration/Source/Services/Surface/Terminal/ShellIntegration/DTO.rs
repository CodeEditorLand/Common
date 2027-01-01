//! # Terminal::ShellIntegration::DTOShellIntegration::DTO: shell-integration data transfer objects
//!
//! ## Contract
//!
//! - `TerminalShellType::DTOTerminalShellType`: fixed discriminant enum mirroring VS Code's
//!   `TerminalShellType::DTOTerminalShellType`.
//! - `ShellIntegration::DTOShellIntegration`: serializable shell-integration state, fields
//!   serialised `camelCase`.
//! - `ShellExecution::DTOShellExecution`: one executed command line with its optional
//!   command, arguments and working directory.
//! - `MUST NOT` renumber `TerminalShellType::DTOTerminalShellType`: Cocoon reads the
//!   discriminant as a wire contract (mechanism: `#[repr(u8)]` and fixed
//!   assignments).
//! - Refuses an unknown discriminant on deserialization (mechanism: serde enum
//!   deserialization).
//!
//! ## Limits
//!
//! - Does not validate command lines or parse them into command and arguments:
//!   `Command` and `Args` stay optional/opaque.
//! - Does not model execution events; they cross the Sky event channel.

/// The shell type a terminal runs.
pub mod TerminalShellType;

/// One terminal's shell-integration state.
pub mod ShellIntegration;

/// One shell execution command line.
pub mod ShellExecution;
