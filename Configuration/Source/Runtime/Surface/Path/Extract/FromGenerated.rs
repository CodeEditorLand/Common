//! # Surface::Path::Extract::FromGenerated: Surface id from Mountain's generated file path; refuses the tree's index

/// Surface id from Mountain's generated file path; refuses the tree's index
/// files.
pub fn Fn(File:&str) -> Option<&str> {
	super::FromTree::Fn(
		super::super::Roots::SurfaceGeneratedRoot::Const,
		File,
		true,
	)
}

use crate::Surface::Path::Roots::{
	RestGeneratedRoot::Const as RestGeneratedRoot,
	SourceRoot::Const as SourceRoot,
	SurfaceGeneratedRoot::Const as SurfaceGeneratedRoot,
	SurfaceOverrideRoot::Const as SurfaceOverrideRoot,
};
