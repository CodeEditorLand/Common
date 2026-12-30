//! # Probe::Terminal::WindowsPath::WindowsRootPath: Resolves `Root` from its environment variable, falling back to `Fallback`

/// Resolves `Root` from its environment variable, falling back to `Fallback`
/// when unset; `Absolute` ignores `Fallback`.
pub fn Fn(
	Root:super::super::WindowsShape::WindowsRoot::Enum,

	Fallback:&str,
) -> String {

	match Root {
		super::super::WindowsShape::WindowsRoot::Enum::SystemRoot => {
			super::EnvOr::Fn(
				super::super::WindowsEnv::SystemRootVariable::Const,

				Fallback,
			)
		},

		super::super::WindowsShape::WindowsRoot::Enum::ProgramFiles => {
			super::EnvOr::Fn(
				super::super::WindowsEnv::ProgramFilesVariable::Const,

				Fallback,
			)
		},

		super::super::WindowsShape::WindowsRoot::Enum::LocalAppData => {
			super::EnvOr::Fn(
				super::super::WindowsEnv::LocalAppDataVariable::Const,

				Fallback,
			)
		},

		super::super::WindowsShape::WindowsRoot::Enum::Absolute => {
			String::new()
		},
	}
}
