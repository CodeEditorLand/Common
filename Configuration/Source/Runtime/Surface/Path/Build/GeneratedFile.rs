//! # Surface::Path::Build::GeneratedFile: Mountain's generated file for `Surface`:

/// Mountain's generated file for `Surface`:
/// `Configuration/Generated/Water/<Surface>.rs`.
pub fn Fn(Surface:&str) -> String {

	format!("{WaterGeneratedRoot}/{Surface}.rs")
}

use crate::Surface::Path::Roots::{
	RestGeneratedRoot::Const as RestGeneratedRoot,
	SourceRoot::Const as SourceRoot,
	WaterGeneratedRoot::Const as WaterGeneratedRoot,
	WaterOverrideRoot::Const as WaterOverrideRoot,
};
