//! # Route::Routes::Representative: the representative Wind route ids derived from Presets

/// The representative Wind route id for each of the 23 route presets, derived
/// from `Presets::Rows::Const`.
pub const Const: [(&'static str, &'static str); 23] =
	super::super::Presets::Representative::Const;
