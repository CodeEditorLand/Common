//! # Common::URI::Scheme::Origin: ingress-origin and webview-navigation policy
//!
//! ## Contract
//!
//! - `Known`: the closed set of `Origin` stamps (`extHost`, `wind`, `mountain`,
//!   `test`, `native`), matching `Common/TypeScript/Function/ Origin.ts` and
//!   `Common::Workbench::IPC::Origin`.
//! - `MayUse(Scheme, Origin) -> bool`: whether a syntactically valid scheme's
//!   row allows the ingress origin.
//! - `NavigationAllowed(Scheme, Host, CustomProtocols) -> bool`: `Allow` rows
//!   pass, `LoopbackOnly` rows pass only for `localhost`, `127.0.0.1` or `::1`,
//!   and every other scheme passes only when present in the panel's
//!   `CustomProtocols`.
//!
//! ## Limits
//!
//! - Ingress origin is a cooperative provenance stamp, not a security boundary;
//!   navigation policy is the actual webview enforcement point.

/// The closed set of ingress origin names.
pub const Known: &[&str] = &["extHost", "wind", "mountain", "test", "native"];

/// Whether the ingress `Origin` may name `Scheme`.
pub fn MayUse(Scheme: &str, Origin: &str) -> bool {
	if !Validate::SchemeSyntax(Scheme) {
		return false;
	}

	Find::Fn(Scheme).Origins.iter().any(|Each| *Each == Origin)
}

/// Whether a webview may navigate to `Scheme` at `Host`.
pub fn NavigationAllowed(
	Scheme: &str,

	Host: Option<&str>,

	CustomProtocols: &[String],
) -> bool {
	match Find::Fn(Scheme).Navigation {
		Navigation::Allow => true,

		Navigation::LoopbackOnly => {
			matches!(Host, Some("localhost") | Some("127.0.0.1") | Some("::1"))
		},

		Navigation::CustomRegistered => {
			CustomProtocols.iter().any(|Each| Each == Scheme)
		},
	}
}

use super::{Find, Row::Navigation, Validate};
