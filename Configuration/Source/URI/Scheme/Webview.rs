//! # Common::URI::Scheme::Webview: custom webview protocol registration policy
//!
//! ## Contract
//!
//! - `IsValidCustomProtocol(Scheme) -> bool`: true when `Scheme` is a lowercase
//!   RFC 3986 scheme name of at most 32 characters and its exact registry row
//!   is not `Reserved` (the webview built-ins `http`, `https`, `tauri`,
//!   `asset`, `ipc`, `data`, `blob`, `about` and `file`).
//!
//! ## Limits
//!
//! - Does not consult runtime panel state; `Origin::NavigationAllowed` owns
//!   whether a registered custom protocol may actually be navigated to.

/// Whether `Scheme` is a valid, non-reserved custom protocol scheme.
pub fn IsValidCustomProtocol(Scheme:&str) -> bool {

	if Scheme.is_empty() || Scheme.len() > 32 {
		return false;
	}

	let mut Characters = Scheme.chars();

	match Characters.next() {
		Some(First) if First.is_ascii_lowercase() => {},

		_ => return false,
	}

	if !Characters.all(|Character| {
		Character.is_ascii_lowercase()

			|| Character.is_ascii_digit()

			|| matches!(Character, '+' | '-' | '.')
	}) {
		return false;
	}

	let Row = Find::Fn(Scheme);

	!(Row.Match == Match::Exact && Row.Reserved)
}

use super::{Find, Row::Match};
