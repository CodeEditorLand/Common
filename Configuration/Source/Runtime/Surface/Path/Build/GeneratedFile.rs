//! # Surface::Path::Build::GeneratedFile: Mountain's generated file for `Surface`:

/// Mountain's generated file for `Surface`:
/// `Configuration/Generated/Surface/<Surface>.rs`.
pub fn Fn(Surface:&str) -> String {
	format!("{SurfaceGeneratedRoot}/{Surface}.rs")
}

use crate::Surface::Path::Roots::{
	RestGeneratedRoot::Const as RestGeneratedRoot,
	SourceRoot::Const as SourceRoot,
	SurfaceGeneratedRoot::Const as SurfaceGeneratedRoot,
	SurfaceOverrideRoot::Const as SurfaceOverrideRoot,
};
