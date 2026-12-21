//! # Common::Probe::OsInfo: the read-only POSIX OS-info files extensions probe
//!
//! ## Contract
//!
//! - `Table:&[&str]`: absolute paths of world-readable OS-info files
//!   (`/etc/os-release`, `/proc/version`, ...) that extensions probe to branch
//!   on distro or kernel.
//! - `Fn(Path:&Path) -> bool`: `true` when `Path` equals any row of `Table`.
//! - `MUST` match by full path equality only: no prefix, substring or
//!   filesystem access (mechanism: `Path` equality against each row).
//!
//! ## Limits
//!
//! - Does not cover directory trees or files outside `Table`; those return
//!   `false`.
//! - The list is static; a new OS-info file must be added to `Table`.
//!
//! Because: `PathSecurity` listed these system files by hand; one shared table
//! keeps the carve-out tight and every Element's copy from drifting.

use std::path::Path;

/// Absolute paths of read-only POSIX OS-info files.
pub const Table:&[&str] = &[
	"/etc/os-release",
	"/etc/lsb-release",
	"/etc/system-release",
	"/etc/redhat-release",
	"/etc/SuSE-release",
	"/etc/debian_version",
	"/etc/alpine-release",
	"/etc/machine-id",
	"/etc/timezone",
	"/etc/localtime",
	"/proc/version",
	"/proc/cpuinfo",
	"/proc/meminfo",
	"/proc/self/status",
	"/proc/self/cgroup",
];

/// Whether `Path` is exactly one of the OS-info files in `Table`.
pub fn Fn(Path:&Path) -> bool { Table.iter().any(|Row| Path == Path::new(Row)) }
