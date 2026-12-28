//! # Probe::Root::Root::Table: Home-relative application-support roots gated on a Land segment

/// Home-relative application-support roots gated on a Land segment.
pub const Const:&[&str] = &[
	super::MacAppSupport::Const,

	super::XdgConfig::Const,

	super::XdgData::Const,
];

use std::path::{Path, PathBuf};
