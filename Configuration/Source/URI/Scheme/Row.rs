//! # Common::URI::Scheme::Row: one URI-scheme registry row
//!
//! ## Contract
//!
//! - `Row`: the complete static policy for one scheme or scheme family:
//!   `Scheme`, `Symbol`, `Family`, `Match`, `Authority`, `Path`, `Owner`,
//!   `Capabilities`, `Origins`, `Navigation`, `Reserved` and `Docs`.
//! - `Family`: the scheme class (`File`, `Untitled`, `Sky`, `Cocoon`, `VSCode`,
//!   `Webview`, `External`, `Product`, `Custom`).
//! - `Match`: `Exact` scheme, `Prefix` pattern ending in `*`, or `Fallback`.
//! - `Authority`: `Forbidden`, `Optional` or `Required`.
//! - `PathRule`: `Any`, `Absolute` (leading `/` or Windows drive path) or
//!   `Opaque` (non-empty and not leading `/`).
//! - `Navigation`: `Allow` (webview built-in), `LoopbackOnly` (`http`/`https`)
//!   or `CustomRegistered` (must be registered on the panel).
//!
//! ## Limits
//!
//! - Static string slices only: the table is compile-time data.

/// One URI-scheme registry row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row {
	/// Exact scheme, prefix pattern ending in `*`, or `*` for the fallback.
	pub Scheme: &'static str,

	/// Generated Rust and TypeScript constant name.
	pub Symbol: &'static str,

	/// Scheme class.
	pub Family: Family,

	/// How `Scheme` matches an input scheme.
	pub Match: Match,

	/// Authority rule.
	pub Authority: Authority,

	/// Path rule.
	pub Path: PathRule,

	/// Handler owner or authority for the scheme.
	pub Owner: &'static str,

	/// Capabilities this scheme exposes.
	pub Capabilities: &'static [super::Capability::SchemeCapabilityEnum],

	/// Ingress `Origin` values allowed to name the scheme.
	pub Origins: &'static [&'static str],

	/// Webview navigation policy.
	pub Navigation: Navigation,

	/// Whether the scheme is reserved and cannot be registered as a custom
	/// webview protocol.
	pub Reserved: bool,

	/// One-line documentation.
	pub Docs: &'static str,
}

/// Scheme class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
	/// Local disk file.
	File,

	/// In-memory unsaved document.
	Untitled,

	/// Renderer event channel.
	Sky,

	/// Extension-host RPC channel.
	Cocoon,

	/// VS Code resource scheme (including the `vscode-*` family).
	VSCode,

	/// Webview host, resource or asset scheme.
	Webview,

	/// External scheme opened by the OS.
	External,

	/// Product deep-link scheme.
	Product,

	/// Any other extension-provided scheme.
	Custom,
}

/// How a row's `Scheme` matches an input scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Match {
	/// Exact scheme.
	Exact,

	/// Prefix pattern ending in `*`.
	Prefix,

	/// Catch-all fallback row for unregistered schemes.
	Fallback,
}

/// Authority rule for a scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Authority {
	/// No authority allowed.
	Forbidden,

	/// Authority allowed but optional.
	Optional,

	/// Authority required.
	Required,
}

/// Path rule for a scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathRule {
	/// Any path accepted.
	Any,

	/// Leading `/` or Windows drive path required.
	Absolute,

	/// Non-empty path not starting with `/`.
	Opaque,
}

/// Webview navigation policy for a scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Navigation {
	/// Always allowed in a webview.
	Allow,

	/// Allowed only for loopback hosts.
	LoopbackOnly,

	/// Allowed only when registered in the panel's custom protocols.
	CustomRegistered,
}
