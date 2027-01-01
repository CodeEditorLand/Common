//! # Domain::Route::Host: the one host-adapter resolution policy
//!
//! ## Contract
//!
//! - `Resolve(Product, Preset, Scheme_Assets) -> (Host, EmbeddedAssets)`:
//!   `Tauri-Server` for `Product == "Server"` or `Preset == "Remote"`; `Tauri`
//!   for `Scheme_Assets == "FileSystem"` outside `Embedded`/`Minimal`;
//!   otherwise `Tauri-Embed`. `EmbeddedAssets` is false only for
//!   `Tauri-Server`.
//! - `Resolve_Of_Process()`: the same over `Product`, `LandPreset` and
//!   `TierSchemeAssets` from the process environment.
//!
//! ## Limits
//!
//! - Pure policy; callers supply the descriptor defaults and resolved tiers.

/// Resolve the host adapter and embedded-asset flag for one profile
/// environment.
pub fn Resolve(
	Product: &str,

	Preset: &str,

	Scheme_Assets: &str,
) -> (String, bool) {
	let Host = if Product == "Server" || Preset == "Remote" {
		String::from("Tauri-Server")
	} else if Scheme_Assets == "FileSystem"
		&& !(Preset == "Embedded" || Preset == "Minimal")
	{
		String::from("Tauri")
	} else {
		String::from("Tauri-Embed")
	};

	let Embedded = Host != "Tauri-Server";

	(Host, Embedded)
}

/// Resolve the host adapter and embedded-asset flag from the process
/// environment.
pub fn Resolve_Of_Process() -> (String, bool) {
	let Product =
		Hosted::Environment::Read::String("Product").unwrap_or_default();

	let Preset =
		Hosted::Environment::Read::String("LandPreset").unwrap_or_default();

	let Scheme = Hosted::Environment::Read::String("TierSchemeAssets")
		.unwrap_or_else(|| String::from("Embedded"));

	Resolve(&Product, &Preset, &Scheme)
}
