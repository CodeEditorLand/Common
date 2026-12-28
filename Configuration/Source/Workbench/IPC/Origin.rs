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
//!   legacy frame); `LegacyOriginOf` is the single shape fallback (wrapped
//!   request or bare `preserveFocus` = `ExtHost`, otherwise the caller's
//!   fallback); `ResolveOrigin` prefers a valid stamp and only falls back for
//!   unstamped frames.
//! - `MUST` keep the legacy shape fallback in this one module so Rust emitters
//!   and the TypeScript Sky guards agree on provenance.
//!
//! ## Limits
//!
//! - Provenance is a cooperative stamp, not a security boundary.
//! - The stamp is advisory for older peers: an unstamped frame resolves through
//!   the legacy shape fallback.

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

/// Shape-only fallback for unstamped legacy frames.
pub fn LegacyOriginOf(
	Wrapped:bool,

	PreserveFocus:bool,

	Fallback:Origin,
) -> Origin {

	if Wrapped || PreserveFocus { Origin::ExtHost } else { Fallback }
}

/// Resolve provenance: a valid stamp always wins, unstamped frames fall back to
/// the historical shape guess.
pub fn ResolveOrigin(
	Stamped:Option<&str>,

	Wrapped:bool,

	PreserveFocus:bool,

	Fallback:Origin,
) -> Origin {

	ReadOrigin(Stamped)
		.unwrap_or_else(|| LegacyOriginOf(Wrapped, PreserveFocus, Fallback))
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
	fn stamped_origin_wins_over_shape() {
		// A Wind frame that happens to look wrapped is still Wind.
		assert_eq!(
			ResolveOrigin(Some("wind"), true, true, Origin::Mountain),

			Origin::Wind
		);

		// An ext-host frame without any legacy shape hint is still ExtHost.
		assert_eq!(
			ResolveOrigin(Some("extHost"), false, false, Origin::Wind),

			Origin::ExtHost
		);
	}

	#[test]
	fn unstamped_frames_keep_legacy_shape_fallback() {
		assert_eq!(
			ResolveOrigin(None, true, false, Origin::Wind),

			Origin::ExtHost
		);

		assert_eq!(
			ResolveOrigin(None, false, true, Origin::Wind),

			Origin::ExtHost
		);

		assert_eq!(
			ResolveOrigin(None, false, false, Origin::Wind),

			Origin::Wind
		);

		// An invalid stamp is treated as unstamped.
		assert_eq!(
			ResolveOrigin(Some("bogus"), false, false, Origin::Mountain),

			Origin::Mountain
		);
	}

	#[test]
	fn origin_field_is_reserved_sibling() {
		assert_eq!(ORIGIN_FIELD, "Origin");
	}
}
