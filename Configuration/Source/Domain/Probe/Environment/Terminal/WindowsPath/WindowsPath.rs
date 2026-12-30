//! # Probe::Terminal::WindowsPath::WindowsPath: Resolves `Row`'s path, using each root's default fallback

/// Resolves `Row`'s path, using each root's default fallback.
pub fn Fn(Row:&super::super::WindowsShape::WindowsShell::Struct) -> String {

	let Fallback = match Row.Root {
		super::super::WindowsShape::WindowsRoot::Enum::SystemRoot => {
			super::super::WindowsEnv::SystemRootFallback::Const
		},

		super::super::WindowsShape::WindowsRoot::Enum::ProgramFiles => {
			super::super::WindowsEnv::ProgramFilesFallback::Const
		},

		super::super::WindowsShape::WindowsRoot::Enum::LocalAppData => {
			super::super::WindowsEnv::LocalAppDataFallback::Const
		},

		super::super::WindowsShape::WindowsRoot::Enum::Absolute => "",
	};

	super::WindowsPathWithFallback::Fn(Row, Fallback)
}
