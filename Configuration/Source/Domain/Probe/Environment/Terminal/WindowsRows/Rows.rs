//! # Probe::Terminal::WindowsRows::Rows: the Windows shell profile rows
//!
//! Router for the Windows shell profile row children; each row owns its
//! contract.

/// Windows WindowsNames::PowerShell::Const profile row.
#[path = "PowerShellRow.rs"]
pub mod PowerShellRow;

/// WindowsNames::PowerShell::Const 7 profile row.
#[path = "PowerShell7Row.rs"]
pub mod PowerShell7Row;

/// Command Prompt profile row.
#[path = "CommandPromptRow.rs"]
pub mod CommandPromptRow;

/// System Git Bash profile row.
#[path = "GitBashRow.rs"]
pub mod GitBashRow;

/// User Git Bash profile row.
#[path = "GitBashUserRow.rs"]
pub mod GitBashUserRow;

/// WindowsNames::WSL::Const profile row.
#[path = "WSLRow.rs"]
pub mod WSLRow;

/// WindowsNames::MSYS2::Const profile row.
#[path = "MSYS2Row.rs"]
pub mod MSYS2Row;

/// WindowsNames::Cygwin::Const profile row.
#[path = "CygwinRow.rs"]
pub mod CygwinRow;
