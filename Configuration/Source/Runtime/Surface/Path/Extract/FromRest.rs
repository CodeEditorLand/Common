//! # Surface::Path::Extract::FromRest: Table id from a Rest-generated file path

/// Table id from a Rest-generated file path.
pub fn Fn(File:&str) -> Option<&str> {
	super::FromTree::Fn(
		super::super::Roots::RestGeneratedRoot::Const,
		File,
		false,
	)
}

use crate::Surface::Path::Roots::{
	RestGeneratedRoot::Const as RestGeneratedRoot,
	SourceRoot::Const as SourceRoot,
	SurfaceGeneratedRoot::Const as SurfaceGeneratedRoot,
	SurfaceOverrideRoot::Const as SurfaceOverrideRoot,
};
