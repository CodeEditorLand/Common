//! # Surface::Path::Build::OverrideFile: Mountain's override file for `Surface`:

/// Mountain's override file for `Surface`:
/// `Configuration/Override/Surface/<Surface>.rs`.
pub fn Fn(Surface:&str) -> String {
	format!("{SurfaceOverrideRoot}/{Surface}.rs")
}

use crate::Surface::Path::Roots::{
	RestGeneratedRoot::Const as RestGeneratedRoot,
	SourceRoot::Const as SourceRoot,
	SurfaceGeneratedRoot::Const as SurfaceGeneratedRoot,
	SurfaceOverrideRoot::Const as SurfaceOverrideRoot,
};
