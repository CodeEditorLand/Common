//! # Probe::Terminal::WindowsPath::WindowsRootPath: resolves `Root` from its environment variable, falling back to `Fallback` when unset; `Absolute` ignores `Fallback`

/// Resolves `Root` from its environment variable, falling back to `Fallback`
/// when unset; `Absolute` ignores `Fallback`.
pub fn Fn(
	Root: super::super::WindowsShape::WindowsRoot::WindowsShapeWindowsRoot,

	Fallback: &str,
) -> String {
	match Root {
		super::super::WindowsShape::WindowsRoot::WindowsShapeWindowsRoot::SystemRoot => {
			super::EnvOr::Fn(
				super::super::WindowsEnv::SystemRootVariable::Const,

				Fallback,
			)
		},

		super::super::WindowsShape::WindowsRoot::WindowsShapeWindowsRoot::ProgramFiles => {
			super::EnvOr::Fn(
				super::super::WindowsEnv::ProgramFilesVariable::Const,

				Fallback,
			)
		},

		super::super::WindowsShape::WindowsRoot::WindowsShapeWindowsRoot::LocalAppData => {
			super::EnvOr::Fn(
				super::super::WindowsEnv::LocalAppDataVariable::Const,

				Fallback,
			)
		},

		super::super::WindowsShape::WindowsRoot::WindowsShapeWindowsRoot::Absolute => {
			String::new()
		},
	}
}
