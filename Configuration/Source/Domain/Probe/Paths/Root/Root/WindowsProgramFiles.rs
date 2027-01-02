//! # Probe::Root::Root::WindowsProgramFiles: the Windows `Program Files` fallback when the environment variable is unset

/// The Windows `Program Files` fallback when the environment variable is
/// unset.
pub const Const: &str = "C:\\Program Files";

use std::path::{Path, PathBuf};
