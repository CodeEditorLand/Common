//! # Surface::Path::Extract::FromElementGenerated: Surface id from `Element`'s generated file path; refuses the tree's index

/// Surface id from `Element`'s generated file path; refuses the tree's index
/// files.
pub fn Fn<'a>(Element:&str, File:&'a str) -> Option<&'a str> {
	super::FromTree::Fn(
		super::super::Roots::ElementGeneratedRoot::Fn(Element),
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
