//! # Probe::OSInfo::Table: Absolute paths of read-only POSIX OS-info files

/// Absolute paths of read-only POSIX OS-info files.
pub const Const:&[&str] = &[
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

use std::path::Path;
