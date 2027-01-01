//! # Probe::Root::Root::XdgConfig: Home-relative fallback root for XDG config

/// Home-relative fallback root for XDG config.
pub const Const: &str = ".config";

use std::path::{Path, PathBuf};
