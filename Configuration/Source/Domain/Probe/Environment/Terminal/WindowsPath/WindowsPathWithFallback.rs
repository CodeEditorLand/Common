//! # Probe::Terminal::WindowsPath::WindowsPathWithFallback: resolves `Row`'s path, using `Fallback` for an unset root environment variable

/// Resolves `Row`'s path, using `Fallback` for an unset root environment
/// variable.
pub fn Fn(
	Row: &super::super::WindowsShape::WindowsShell::WindowsShapeWindowsShell,

	Fallback: &str,
) -> String {
	if Row.Root == super::super::WindowsShape::WindowsRoot::WindowsShapeWindowsRoot::Absolute {
		Row.Path.to_string()
	} else {
		format!(
			"{}{}",

			super::WindowsRootPath::Fn(Row.Root, Fallback),

			Row.Path
		)
	}
}
