//! # Surface::Path::Build::GeneratedFile: Mountain's generated file for `Surface`:

/// Mountain's generated file for `Surface`:
/// `Configuration/Generated/Water/<Surface>.rs`.
pub fn Fn(Surface:&str) -> String {
	format!("{WaterGeneratedRoot}/{Surface}.rs")
}

use crate::Surface::Path::Roots::SourceRoot::Const as SourceRoot;
use crate::Surface::Path::Roots::WaterGeneratedRoot::Const as WaterGeneratedRoot;
use crate::Surface::Path::Roots::WaterOverrideRoot::Const as WaterOverrideRoot;
use crate::Surface::Path::Roots::RestGeneratedRoot::Const as RestGeneratedRoot;
