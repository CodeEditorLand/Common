//! # Surface::Path::Extract::FromTile: Surface id from a tile id; `None` unless it starts with `<Element>/`

/// Surface id from a tile id; `None` unless it starts with `<Element>/`.
pub fn Fn<'a>(Element:&str, Tile:&'a str) -> Option<&'a str> {
	let Surface = Tile.strip_prefix(Element)?.strip_prefix('/')?;

	(!Surface.is_empty()).then_some(Surface)
}

use crate::Surface::Path::Roots::SourceRoot::Const as SourceRoot;
use crate::Surface::Path::Roots::WaterGeneratedRoot::Const as WaterGeneratedRoot;
use crate::Surface::Path::Roots::WaterOverrideRoot::Const as WaterOverrideRoot;
use crate::Surface::Path::Roots::RestGeneratedRoot::Const as RestGeneratedRoot;
