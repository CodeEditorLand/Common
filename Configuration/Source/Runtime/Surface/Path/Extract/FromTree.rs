//! # Surface::Path::Extract::FromTree: Extracts the surface id under `Prefix`, requiring a `/` separator and `.rs`

/// Extracts the surface id under `Prefix`, requiring a `/` separator and `.rs`
/// suffix, and optionally refusing index names.
pub(super) fn Fn<'a>(
	Prefix:&str,

	File:&'a str,

	RefuseIndex:bool,
) -> Option<&'a str> {

	let Relative = File.strip_prefix(Prefix)?.strip_prefix('/')?;

	let Surface = Relative.strip_suffix(".rs")?;

	if Surface.is_empty() {
		return None;
	}

	if RefuseIndex
		&& matches!(Surface, "Module" | "Matrix" | "ILanguageFeaturesService")

	{
		return None;
	}

	Some(Surface)
}

use crate::Surface::Path::Roots::{
	RestGeneratedRoot::Const as RestGeneratedRoot,
	SourceRoot::Const as SourceRoot,
	WaterGeneratedRoot::Const as WaterGeneratedRoot,
	WaterOverrideRoot::Const as WaterOverrideRoot,
};
