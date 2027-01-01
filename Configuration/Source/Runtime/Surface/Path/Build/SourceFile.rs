//! # Surface::Path::Build::SourceFile: Manual source file for `Surface`: `Configuration/Source/<Surface>.rs`

/// Manual source file for `Surface`: `Configuration/Source/<Surface>.rs`.
pub fn Fn(Surface: &str) -> String { format!("{SourceRoot}/{Surface}.rs") }

use crate::Surface::Path::Roots::{
	RestGeneratedRoot::Const as RestGeneratedRoot,
	SourceRoot::Const as SourceRoot,
	SurfaceGeneratedRoot::Const as SurfaceGeneratedRoot,
	SurfaceOverrideRoot::Const as SurfaceOverrideRoot,
};
