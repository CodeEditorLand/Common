//! # Surface::Path::Extract::FromSource: Surface id from a manual source file path

use crate::Surface::Path::Roots::SourceRoot::Const as SourceRoot;
use crate::Surface::Path::Roots::WaterGeneratedRoot::Const as WaterGeneratedRoot;
use crate::Surface::Path::Roots::WaterOverrideRoot::Const as WaterOverrideRoot;
use crate::Surface::Path::Roots::RestGeneratedRoot::Const as RestGeneratedRoot;

/// Surface id from a manual source file path.
pub fn Fn(File:&str) -> Option<&str> {
	super::FromTree::Fn(super::super::Roots::SourceRoot::Const, File, false)
}
