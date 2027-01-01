//! # Common::Boundary::Scan::Dependency_Section: whether a header is a Cargo dependency table

/// Whether `Section` is one of Cargo's dependency table headers, including a
/// target-specific variant such as `[target.'cfg(unix)'.dependencies]`.
pub(super) fn Fn(Section:&str) -> bool {

	Section == "[dependencies]"
		|| Section == "[build-dependencies]"
		|| Section == "[dev-dependencies]"
		|| Section.ends_with(".dependencies]")

		|| Section.ends_with(".build-dependencies]")

		|| Section.ends_with(".dev-dependencies]")
}
