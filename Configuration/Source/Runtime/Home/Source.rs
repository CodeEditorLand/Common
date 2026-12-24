//! # Home::Source: The `Element/Common/Configuration/Source` directory

use std::path::{Path, PathBuf};

/// The `Element/Common/Configuration/Source` directory.
pub fn Fn() -> PathBuf { super::Root::Fn().join("Configuration").join("Source") }
