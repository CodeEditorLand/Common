//! # Surface::Path::Extract::FromTree: extracts the surface id under `Prefix`, requiring a `/` separator and `.rs` suffix

/// Extracts the surface id under `Prefix`, requiring a `/` separator and `.rs`
/// suffix.
pub(super) fn Fn<'a>(Prefix: &str, File: &'a str) -> Option<&'a str> {
	let Relative = File.strip_prefix(Prefix)?.strip_prefix('/')?;

	let Surface = Relative.strip_suffix(".rs")?;

	if Surface.is_empty() {
		return None;
	}

	Some(Surface)
}

use crate::Surface::Path::Roots::{
	RestGeneratedRoot::Const as RestGeneratedRoot,
	SourceRoot::Const as SourceRoot,
	SurfaceGeneratedRoot::Const as SurfaceGeneratedRoot,
	SurfaceOverrideRoot::Const as SurfaceOverrideRoot,
};
