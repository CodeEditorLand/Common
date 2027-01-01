//! # Common::Boundary::Report::Detail_Prefix: the shared detail prefix counts

/// The shared detail prefix: files, forbidden refs/files/deps, ledgers and
/// facades counts.
pub fn Fn(
	Files_Scanned: usize,

	Forbidden_Refs: usize,

	Research_Files: usize,

	Research_Deps: usize,

	Local_Ledgers: usize,

	Facades: usize,
) -> String {
	format!(
		"files {} scanned; forbidden refs {} files {} deps {}; local ledgers {} \
		 facades {}",
		Files_Scanned,
		Forbidden_Refs,
		Research_Files,
		Research_Deps,
		Local_Ledgers,
		Facades,
	)
}
