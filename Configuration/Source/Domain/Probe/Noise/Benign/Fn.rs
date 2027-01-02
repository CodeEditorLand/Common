//! # Probe::Benign::Fn: Whether `Path` contains any substring listed as an optional probe

/// Whether `Path` contains any substring listed as an optional probe.
///
/// Incoming paths are normalised to `/` separators first, so a Windows
/// `\`-separated probe path matches the same slash-based `Table::Const` row.
pub fn Fn(Path: &str) -> bool {
	let Normalised = Spatial::Path::Slash::Fn(Path);

	super::Table::Const.iter().any(|Needle| Normalised.contains(*Needle))
}
