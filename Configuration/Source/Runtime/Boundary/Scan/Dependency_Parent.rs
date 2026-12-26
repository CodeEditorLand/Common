//! # Common::Boundary::Scan::Dependency_Parent: whether a parent is a dependency table header

/// Whether `Parent` is a dependency table header without brackets.
pub(super) fn Fn(Parent:&str) -> bool {

	Parent == "dependencies"
		|| Parent == "build-dependencies"
		|| Parent == "dev-dependencies"
		|| Parent.ends_with(".dependencies")

		|| Parent.ends_with(".build-dependencies")

		|| Parent.ends_with(".dev-dependencies")
}
