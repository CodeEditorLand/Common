//! # Probe::Terminal::WindowsRows: Windows shell profile rows and their ordered table
//!
//! ## Contract
//!
//! - Declares `Rows` (`PowerShellRow`, `PowerShell7Row`, `CommandPromptRow`,
//!   `GitBashRow`, `GitBashUserRow`, `WSLRow`, `MSYS2Row`, `CygwinRow`) and
//!   `Table` (`WindowsShells`); each child owns its row or table contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the row children own the profile
//!   shapes and `WindowsShells` owns the probe order.
//!
//! ## Categories
//!
//! - `Rows` groups the eight Windows shell profile rows.
//! - `Table` groups the ordered `WindowsShells` table.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`WindowsRows::<Child>`) remains valid.
//!
//! Schema index: this file declares its category routers and holds no
//! definition of its own.

pub mod Rows;

pub mod Table;

pub use Rows::*;

pub use Table::*;
