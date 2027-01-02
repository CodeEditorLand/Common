//! # Route::Routes::Find: finds one numbered route or R24 variant row by identity

/// Finds one numbered route or `R24` variant row by identity.
pub fn Fn(ID: &str) -> Option<&'static super::Descriptor::Struct> {
	super::Const::Const.iter().find(|Each| Each.ID == ID)
}
