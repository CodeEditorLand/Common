//! # Surface::Path::Build::OverrideFile: Mountain's override file for `Surface`:

/// Mountain's override file for `Surface`:
/// `Configuration/Override/Water/<Surface>.rs`.
pub fn Fn(Surface:&str) -> String {

	format!("{WaterOverrideRoot}/{Surface}.rs")
}

use crate::Surface::Path::Roots::{
	RestGeneratedRoot::Const as RestGeneratedRoot,
	SourceRoot::Const as SourceRoot,
	WaterGeneratedRoot::Const as WaterGeneratedRoot,
	WaterOverrideRoot::Const as WaterOverrideRoot,
};
