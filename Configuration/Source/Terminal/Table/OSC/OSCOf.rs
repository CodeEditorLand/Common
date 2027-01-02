//! # Common::Terminal::Table::OSC::OSCOf: looks up an OSC row by `Ps` and either upstream or Land code

/// Looks up an OSC row by `Ps` and either upstream or Land code.
pub fn Fn(
	Ps: u16,

	Code: &str,
) -> Option<&'static super::super::super::OSC::Row> {
	super::Rows::Const.iter().find(|Each| {
		Each.Ps == Ps && (Each.Code == Code || Each.LandCode == Code)
	})
}
