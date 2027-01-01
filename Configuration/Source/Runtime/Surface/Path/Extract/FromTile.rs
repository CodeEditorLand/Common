//! # Surface::Path::Extract::FromTile: Surface id from a tile id; `None` unless it starts with `<Element>/`

/// Surface id from a tile id; `None` unless it starts with `<Element>/`.
pub fn Fn<'a>(Element: &str, Tile: &'a str) -> Option<&'a str> {
	let Surface = Tile.strip_prefix(Element)?.strip_prefix('/')?;

	(!Surface.is_empty()).then_some(Surface)
}

use crate::Surface::Path::Roots::{
	RestGeneratedRoot::Const as RestGeneratedRoot,
	SourceRoot::Const as SourceRoot,
	SurfaceGeneratedRoot::Const as SurfaceGeneratedRoot,
	SurfaceOverrideRoot::Const as SurfaceOverrideRoot,
};
