//! # Common::TauriConfig::Row: one Tauri configuration entry
//!
//! ## Contract
//!
//! - `Row`: the single record type shared by Rest's `Fact::TauriConfig`
//!   collector and any consumer of `Generated/Fact/tauriConfig.json`: `Key`
//!   (the dotted path, e.g. `identifier`, `bundle.resources`,
//!   `app.windows[0].title`), `Value` (the scalar text or the compact JSON text
//!   of a container), `Kind` (`string`, `number`, `bool`, `null`, `array` or
//!   `object`) and `Origin` (`<file>#<Key>`, the declaring config file plus
//!   the row's dotted key path).
//! - `MUST` carry the origin of every row so a consumer can point back to the
//!   upstream `tauri.conf.json` entry by its stable key identity.
//!
//! ## Limits
//!
//! - Holds no derivation logic: the collector derives the origin from the
//!   declaring file and the row key when reflecting the JSON.
//!
//! Because: the Tauri configuration is authored in Mountain, not here; this
//! record only carries the reflected facts.

/// One config entry row reflected from Mountain's `tauri.conf.json`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Row {
	/// The dotted path of the entry (e.g. `identifier`, `bundle.icon[0]`).
	pub Key: String,

	/// The scalar text or compact JSON text of the entry.
	pub Value: String,

	/// The value kind: `string`, `number`, `bool`, `null`, `array` or
	/// `object`.
	pub Kind: String,

	/// The upstream origin: `Element/Mountain/tauri.conf.json#<Key>`.
	pub Origin: String,
}
