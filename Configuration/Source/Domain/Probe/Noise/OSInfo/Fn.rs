//! # Probe::OSInfo::Fn: Whether `Path` is exactly one of the OS-info files in `Table`

use std::path::Path;

/// Whether `Path` is exactly one of the OS-info files in `Table::Const`.
pub fn Fn(Path:&Path) -> bool { super::Table::Const.iter().any(|Row| Path == Path::new(Row)) }
