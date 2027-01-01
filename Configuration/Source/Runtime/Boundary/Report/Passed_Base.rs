//! # Common::Boundary::Report::Passed_Base: whether the shared boundary conditions hold

/// Whether the shared boundary conditions hold: no forbidden refs/files/deps,
/// no local ledgers or facades, `Silent == 0` and the plane declared.
pub fn Fn(
	Forbidden_Refs: &[String],

	Research_Files: &[String],

	Research_Deps: &[String],

	Local_Ledgers: &[String],

	Facades: &[String],

	Silent: usize,

	Plane_Declared: bool,
) -> bool {
	Forbidden_Refs.is_empty()
		&& Research_Files.is_empty()
		&& Research_Deps.is_empty()
		&& Local_Ledgers.is_empty()
		&& Facades.is_empty()
		&& Silent == 0
		&& Plane_Declared
}
