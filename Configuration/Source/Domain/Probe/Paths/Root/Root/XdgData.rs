//! # Probe::Root::Root::XdgData: Home-relative fallback root for XDG data

/// Home-relative fallback root for XDG data.
pub const Const: &str = ".local/share";

use std::path::{Path, PathBuf};
