//! # Common::Terminal::Persistence: one terminal persistence/setting row
//!
//! ## Contract
//!
//! - `Row`: one terminal setting or storage key: stable `ID`, generated
//!   `Symbol` (`Setting_<Symbol>`), `Key`, `Kind`, value `ValueType`,
//!   `Default`, `EnumValues`, configuration `Scope`, whether Land currently
//!   consumes it (`Implemented`), `Owner` and upstream citation.
//! - `Kind`: `Setting`, `PlatformSetting` (key gets a
//!   `.windows`/`.osx`/`.linux` suffix at read time), `LegacySetting`
//!   (Land-only legacy key) or `StorageKey` (owned by another registry, `Key`
//!   empty).
//! - `ValueType`: `Boolean`, `String`, `Integer`, `Number`, `Object`, `Array`
//!   or `Dynamic` (default depends on product quality or runtime input).
//!
//! ## Limits
//!
//! - The `terminal:layoutInfo` storage key is owned by
//!   `Common::IPC::Channel::Wire::Terminal_Layout_Info`; its row keeps `Key`
//!   empty and names that owner so the literal is never duplicated here.

/// One terminal persistence/setting row.
#[derive(Clone, Copy, Debug)]
pub struct Row {
	/// Stable row id.
	pub ID: &'static str,

	/// Generated Rust constant suffix (`Setting_<Symbol>`).
	pub Symbol: &'static str,

	/// Setting or storage key (`""` for `StorageKey` rows owned elsewhere).
	pub Key: &'static str,

	/// Setting category.
	pub Kind: Kind,

	/// Value type.
	pub ValueType: ValueType,

	/// Default value as text (`<dynamic>` when product/runtime derived).
	pub Default: &'static str,

	/// Allowed enum values (empty when unrestricted).
	pub EnumValues: &'static [&'static str],

	/// Configuration scope (`window`, `application` or `workspace`).
	pub Scope: &'static str,

	/// Whether Land currently reads or writes the key.
	pub Implemented: bool,

	/// Owning component.
	pub Owner: &'static str,

	/// Upstream or Land citation.
	pub Upstream: &'static str,
}

/// Setting category.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
	/// Platform-independent setting key.
	Setting,

	/// Setting key that receives a `.windows`/`.osx`/`.linux` suffix.
	PlatformSetting,

	/// Land legacy setting key.
	LegacySetting,

	/// Storage key owned by another registry (`Key` empty).
	StorageKey,
}

/// Setting value type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueType {
	/// Boolean.
	Boolean,

	/// String.
	String,

	/// Integer.
	Integer,

	/// Number.
	Number,

	/// Object.
	Object,

	/// Array.
	Array,

	/// Product- or runtime-derived default.
	Dynamic,
}
