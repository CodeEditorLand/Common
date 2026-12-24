//! # Probe::Root::Root::Table: Home-relative application-support roots gated on a Land segment

use std::path::{Path, PathBuf};

/// Home-relative application-support roots gated on a Land segment.
pub const Const:&[&str] = &[super::MacAppSupport::Const, super::XdgConfig::Const, super::XdgData::Const];
