//! # Probe::Terminal::WindowsPath::WindowsPath: Resolves `Row`'s path, using each root's default fallback

/// Resolves `Row`'s path, using each root's default fallback.
pub fn Fn(
	Row: &super::super::WindowsShape::WindowsShell::WindowsShapeWindowsShell,
) -> String {
	let Fallback = match Row.Root {
		super::super::WindowsShape::WindowsRoot::WindowsShapeWindowsRoot::SystemRoot => {
			super::super::WindowsEnv::SystemRootFallback::Const
		},

		super::super::WindowsShape::WindowsRoot::WindowsShapeWindowsRoot::ProgramFiles => {
			super::super::WindowsEnv::ProgramFilesFallback::Const
		},

		super::super::WindowsShape::WindowsRoot::WindowsShapeWindowsRoot::LocalAppData => {
			super::super::WindowsEnv::LocalAppDataFallback::Const
		},

		super::super::WindowsShape::WindowsRoot::WindowsShapeWindowsRoot::Absolute => "",
	};

	super::WindowsPathWithFallback::Fn(Row, Fallback)
}
