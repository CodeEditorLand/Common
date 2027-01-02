//! # Common::Terminal::Table::DefaultStep::DefaultStepsFor: returns the ordered non-fallback default steps for `Platform`

/// Returns the ordered non-fallback default steps for `Platform`.
pub fn Fn(
	Platform: super::super::super::Platform::TerminalPlatformEnumType,
) -> Vec<&'static super::super::super::DefaultStep::Row> {
	let mut Rows: Vec<&'static super::super::super::DefaultStep::Row> =
		super::Rows::Const
			.iter()
			.filter(|Each| {
				Each.Platform == Platform
					&& Each.Kind
						!= super::super::super::DefaultStep::Kind::Fallback
			})
			.collect();

	Rows.sort_by_key(|Each| Each.Order);

	Rows
}
