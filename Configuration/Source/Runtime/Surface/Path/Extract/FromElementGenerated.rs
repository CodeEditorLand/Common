//! # Surface::Path::Extract::FromElementGenerated: Surface id from `Element`'s generated file path; refuses the tree's index

use crate::Surface::Path::Roots::SourceRoot::Const as SourceRoot;
use crate::Surface::Path::Roots::WaterGeneratedRoot::Const as WaterGeneratedRoot;
use crate::Surface::Path::Roots::WaterOverrideRoot::Const as WaterOverrideRoot;
use crate::Surface::Path::Roots::RestGeneratedRoot::Const as RestGeneratedRoot;

/// Surface id from `Element`'s generated file path; refuses the tree's index
/// files.
pub fn Fn<'a>(Element:&str, File:&'a str) -> Option<&'a str> {
	super::FromTree::Fn(super::super::Roots::ElementGeneratedRoot::Fn(Element), File, true)
}
