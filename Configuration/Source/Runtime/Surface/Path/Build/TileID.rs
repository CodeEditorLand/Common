//! # Surface::Path::Build::TileID: Tile id for `Surface` under `Element`: `<Element>/<Surface>`

use crate::Surface::Path::Roots::SourceRoot::Const as SourceRoot;
use crate::Surface::Path::Roots::WaterGeneratedRoot::Const as WaterGeneratedRoot;
use crate::Surface::Path::Roots::WaterOverrideRoot::Const as WaterOverrideRoot;
use crate::Surface::Path::Roots::RestGeneratedRoot::Const as RestGeneratedRoot;

/// Tile id for `Surface` under `Element`: `<Element>/<Surface>`.
pub fn Fn(Element:&str, Surface:&str) -> String {
	format!("{Element}/{Surface}")
}
