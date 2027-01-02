//! # Route::Routes::Find_Named: finds one named route row by name

/// Finds one named route row (preset or alias) by name.
pub fn Fn(Name: &str) -> Option<&'static super::super::Presets::Row::Struct> {
	super::Named_Rows::Const.iter().find(|Each| Each.Name == Name)
}
