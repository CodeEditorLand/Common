//! # Home::Source: The `Element/Common/Configuration/Source` directory

/// The `Element/Common/Configuration/Source` directory.
pub fn Fn() -> PathBuf {

	super::Root::Fn().join("Configuration").join("Source")
}

use std::path::{Path, PathBuf};
