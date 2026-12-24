//! # Surface::Path::Build::RestFile: Rest-generated table file: `Configuration/Generated/Rest/<Table>.rs`

use crate::Surface::Path::Roots::SourceRoot::Const as SourceRoot;
use crate::Surface::Path::Roots::WaterGeneratedRoot::Const as WaterGeneratedRoot;
use crate::Surface::Path::Roots::WaterOverrideRoot::Const as WaterOverrideRoot;
use crate::Surface::Path::Roots::RestGeneratedRoot::Const as RestGeneratedRoot;

/// Rest-generated table file: `Configuration/Generated/Rest/<Table>.rs`.
pub fn Fn(Table:&str) -> String {
	format!("{RestGeneratedRoot}/{Table}.rs")
}
