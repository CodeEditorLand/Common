//! # Common::Probe::OSInfo: the read-only POSIX OS-info files extensions probe
//!
//! ## Contract
//!
//! - `Table::Const:&[&str]`: absolute paths of world-readable OS-info files
//!   (`/etc/os-release`, `/proc/version`, ...) that extensions probe to branch
//!   on distro or kernel.
//! - `Fn::Fn(Path:&Path) -> bool`: `true` when `Path` equals any row of
//!   `Table::Const`.
//! - `MUST` match by full path equality only: no prefix, substring or
//!   filesystem access (mechanism: `Path` equality against each row).
//!
//! ## Limits
//!
//! - Does not cover directory trees or files outside `Table::Const`; those
//!   return `false`.
//! - The list is static; a new OS-info file must be added to `Table::Const`.
//!
//! Because: `PathSecurity` listed these system files by hand; one shared table
//! keeps the carve-out tight and every Element's copy from drifting.

/// Absolute paths of read-only POSIX OS-info files.
pub mod Table;

/// Whether `Path` is exactly one of the OS-info files in `Table::Const`.
pub mod Fn;
