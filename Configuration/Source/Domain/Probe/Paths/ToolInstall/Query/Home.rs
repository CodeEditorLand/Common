//! # Probe::ToolInstall::Query::Home: Returns `$HOME`, or `None` when unset

use std::path::PathBuf;

/// Returns `$HOME`, or `None` when unset.
pub(super) fn Fn() -> Option<String> { std::env::var(super::super::Environment::HomeEnv::Const).ok() }
