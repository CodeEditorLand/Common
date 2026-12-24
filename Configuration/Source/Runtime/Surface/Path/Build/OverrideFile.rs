//! # Surface::Path::Build::OverrideFile: Mountain's override file for `Surface`:

use crate::Surface::Path::Roots::SourceRoot::Const as SourceRoot;
use crate::Surface::Path::Roots::WaterGeneratedRoot::Const as WaterGeneratedRoot;
use crate::Surface::Path::Roots::WaterOverrideRoot::Const as WaterOverrideRoot;
use crate::Surface::Path::Roots::RestGeneratedRoot::Const as RestGeneratedRoot;

/// Mountain's override file for `Surface`:
/// `Configuration/Override/Water/<Surface>.rs`.
pub fn Fn(Surface:&str) -> String {
	format!("{WaterOverrideRoot}/{Surface}.rs")
}
