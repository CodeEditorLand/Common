//! # Probe::Root::Root::XdgData: Home-relative fallback root for XDG data

use std::path::{Path, PathBuf};

/// Home-relative fallback root for XDG data.
pub const Const:&str = ".local/share";
