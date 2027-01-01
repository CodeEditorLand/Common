//! # Probe::ToolInstall::Query::Home: Returns `$HOME`, or `None` when unset

/// Returns `$HOME`, or `None` when unset.
pub(super) fn Fn() -> Option<String> {

	Hosted::Environment::Read::String(super::super::Environment::HomeEnv::Const)
}

use std::path::PathBuf;
