//! # Common::Terminal::Table::DefaultStep::FallbackFor: returns the fallback default step for `Platform`

/// Returns the fallback default step for `Platform`.
pub fn Fn(
	Platform: super::super::super::Platform::TerminalPlatformEnumType,
) -> Option<&'static super::super::super::DefaultStep::Row> {
	super::Rows::Const.iter().find(|Each| {
		Each.Platform == Platform
			&& Each.Kind == super::super::super::DefaultStep::Kind::Fallback
	})
}
