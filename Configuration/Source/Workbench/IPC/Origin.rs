//! # IPC::Origin: typed request-origin provenance shared by Wind, Mountain and Sky.
//!
//! ## Contract
//!
//! - `Origin` is the closed set of ingress origins: `ExtHost`, `Wind`,
//!   `Mountain`, `Test`, `Native`; `AsStr` / `FromStr` map them to and from the
//!   camelCase wire strings (`extHost`, `wind`, `mountain`, `test`, `native`)
//!   that `Element/Common/TypeScript/Function/Origin.ts` mirrors.
//! - `ORIGIN_FIELD` (`"Origin"`) is the reserved sibling field carrying the
//!   stamp on wire frames. It sits beside `RequestIdentifier`/`Payload` on the
//!   existing envelope and is never an element of the positional `params`
//!   array.
//! - `ReadOrigin` returns `None` for a missing or unknown stamp (an unstamped
//!   legacy frame). `ResolveOrigin(Stamped, Compatibility)` prefers a valid
//!   stamp and otherwise uses the caller's descriptor-derived compatibility
//!   origin; there is no shape guess.
//! - `MUST` keep origin resolution in this one module so Rust emitters and the
//!   TypeScript Sky guards agree on provenance.
//!
//! ## Limits
//!
//! - Provenance is a cooperative stamp, not a security boundary.
//! - Unstamped frames from older peers resolve to the explicit compatibility
//!   origin supplied by the caller (Mountain-origin relay compatibility), never
//!   to an inferred shape.

/// Reserved sibling field carrying the origin stamp on wire frames.
pub const ORIGIN_FIELD:&str = "Origin";

/// Closed set of request origins.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Origin {

	/// A request that originated in the extension host (Cocoon).
	ExtHost,

	/// A request that entered through Wind's renderer shell.
	Wind,

	/// A request initiated by Mountain itself (relay, deep link, bootstrap).
	Mountain,

	/// A request produced by a test harness.
	Test,

	/// A request from a native host path.
	Native,
}

impl Origin {

	/// The camelCase wire string for this origin.
	pub const fn AsStr(self) -> &'static str {
		match self {
			Self::ExtHost => "extHost",

			Self::Wind => "wind",

			Self::Mountain => "mountain",

			Self::Test => "test",

			Self::Native => "native",
		}
	}

	/// Parse a camelCase wire string; unknown or empty text is `None`.
	pub fn FromStr(Text:&str) -> Option<Self> {
		match Text {
			"extHost" => Some(Self::ExtHost),

			"wind" => Some(Self::Wind),

			"mountain" => Some(Self::Mountain),

			"test" => Some(Self::Test),

			"native" => Some(Self::Native),

			_ => None,
		}
	}
}

/// Read a valid stamped origin; `None` means an unstamped legacy frame.
pub fn ReadOrigin(Stamped:Option<&str>) -> Option<Origin> {

	Stamped.and_then(Origin::FromStr)
}

/// Resolve provenance: a valid stamp always wins; unstamped frames take the
/// caller's descriptor-derived compatibility origin (no shape guess).
pub fn ResolveOrigin(Stamped:Option<&str>, Compatibility:Origin) -> Origin {

	ReadOrigin(Stamped).unwrap_or(Compatibility)
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn wire_strings_round_trip() {
		for OriginValue in [
			Origin::ExtHost,

			Origin::Wind,

			Origin::Mountain,

			Origin::Test,

			Origin::Native,
		] {
			assert_eq!(Origin::FromStr(OriginValue.AsStr()), Some(OriginValue));
		}

		assert_eq!(Origin::FromStr(""), None);

		assert_eq!(Origin::FromStr("ExtHost"), None);

		assert_eq!(Origin::FromStr("unknown"), None);
	}

	#[test]
	fn stamped_origin_wins_over_compatibility() {
		assert_eq!(
			ResolveOrigin(Some("wind"), Origin::Mountain),

			Origin::Wind
		);

		assert_eq!(
			ResolveOrigin(Some("extHost"), Origin::Wind),

			Origin::ExtHost
		);
	}

	#[test]
	fn unstamped_frames_take_compatibility_origin_without_shape_guess() {
		// Legacy relay frames are Mountain-compatible; no wrapped/preserveFocus shape inference exists.
		assert_eq!(
			ResolveOrigin(None, Origin::Mountain),

			Origin::Mountain
		);

		assert_eq!(ResolveOrigin(None, Origin::Wind), Origin::Wind);

		// An invalid stamp is treated as unstamped.
		assert_eq!(
			ResolveOrigin(Some("bogus"), Origin::Mountain),

			Origin::Mountain
		);
	}

	#[test]
	fn origin_field_is_reserved_sibling() {
		assert_eq!(ORIGIN_FIELD, "Origin");
	}
}
