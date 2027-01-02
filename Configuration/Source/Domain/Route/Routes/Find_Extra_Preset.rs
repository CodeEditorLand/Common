//! # Route::Routes::Find_Extra_Preset: finds one extra preset row by name

/// Finds one extra preset row (`Legacy`, `Offline`) by name.
pub fn Fn(Name: &str) -> Option<&'static super::super::Presets::Row::Struct> {
	super::Extra_Presets::Const.iter().find(|Each| Each.Name == Name)
}
