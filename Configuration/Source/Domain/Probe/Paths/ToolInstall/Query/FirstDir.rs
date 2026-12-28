//! # Probe::ToolInstall::Query::FirstDir: Resolves the first row of `Tool` to a directory

/// Resolves the first row of `Tool` to a directory.
pub fn Fn(Tool:&str) -> Option<PathBuf> {

	super::Rows::Fn(Tool).next().and_then(super::Dir::Fn)
}

use std::path::PathBuf;
