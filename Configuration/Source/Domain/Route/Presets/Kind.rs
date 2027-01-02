//! # Route::Presets::Kind: closed kind discriminator for one row in the unified route preset table

/// Closed kind discriminator for one row in the unified route preset table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	/// One of the 23 canonical route presets.
	Preset,

	/// One route alias resolving to a numbered route base.
	Alias,

	/// One extra Wind preset (`Legacy` or `Offline`).
	ExtraPreset,
}
