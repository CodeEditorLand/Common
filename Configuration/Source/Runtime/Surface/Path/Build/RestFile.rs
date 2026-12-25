//! # Surface::Path::Build::RestFile: Rest-generated table file: `Configuration/Generated/Rest/<Table>.rs`

/// Rest-generated table file: `Configuration/Generated/Rest/<Table>.rs`.
pub fn Fn(Table:&str) -> String { format!("{RestGeneratedRoot}/{Table}.rs") }

use crate::Surface::Path::Roots::{
	RestGeneratedRoot::Const as RestGeneratedRoot,
	SourceRoot::Const as SourceRoot,
	WaterGeneratedRoot::Const as WaterGeneratedRoot,
	WaterOverrideRoot::Const as WaterOverrideRoot,
};
