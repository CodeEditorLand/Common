//! # Surface::Path::Build::TileID: Tile id for `Surface` under `Element`: `<Element>/<Surface>`

/// Tile id for `Surface` under `Element`: `<Element>/<Surface>`.
pub fn Fn(Element: &str, Surface: &str) -> String {
	format!("{Element}/{Surface}")
}

use crate::Surface::Path::Roots::{
	RestGeneratedRoot::Const as RestGeneratedRoot,
	SourceRoot::Const as SourceRoot,
	SurfaceGeneratedRoot::Const as SurfaceGeneratedRoot,
	SurfaceOverrideRoot::Const as SurfaceOverrideRoot,
};
