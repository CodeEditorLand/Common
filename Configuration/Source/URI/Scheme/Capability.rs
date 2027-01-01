//! # Common::URI::Scheme::Capability: scheme capability vocabulary and predicates
//!
//! ## Contract
//!
//! - `SchemeCapabilityEnum`: `Read`, `Write`, `Hierarchical`, `Document`, `ExternalOpen`,
//!   `WebviewHost`, `WebviewResource`, `WebviewAsset`, `WebviewInternal`,
//!   `DeepLink`, `Channel` and `ExtensionOwned`.
//! - `Has(Row, Capability) -> bool`: whether the row declares the capability.
//! - `ExternalOpen(Scheme) -> bool`: true when an exact row for `Scheme`
//!   declares `ExternalOpen`; case-sensitive so callers that already lowercase
//!   keep the historical predicate contract.
//! - `OpenExternal(Scheme) -> bool`: the single OS-open admission policy for
//!   the native external-open dispatch (Vine `openExternal`, Mountain
//!   `NativeHost::OpenExternal` and `urlHandler:open`): true for a
//!   syntactically valid scheme whose row family is `External`, `Product` or
//!   `Custom` (external-open schemes, product deep links and custom
//!   extension/fallback schemes); refuses `File`, `Untitled`, `Sky`, `Cocoon`,
//!   `VSCode` and `Webview` internal schemes and invalid syntax.
//!
//! ## Limits
//!
//! - Capabilities describe policy, not runtime availability; a scheme whose
//!   provider is not registered still fails at the provider registry.
//! - `OpenExternal` resolves through `Find`, so it is ASCII-case-insensitive;
//!   `ExternalOpen` stays the narrower case-sensitive editor-route predicate.

/// One capability a URI scheme exposes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchemeCapabilityEnum {

	/// Readable resource.
	Read,

	/// Writable resource.
	Write,

	/// Hierarchical path resource.
	Hierarchical,

	/// Text or notebook document resource.
	Document,

	/// Sent to the OS opener instead of the editor.
	ExternalOpen,

	/// Webview host page.
	WebviewHost,

	/// Webview resource proxy.
	WebviewResource,

	/// Webview shell asset.
	WebviewAsset,

	/// Webview/Tauri internal scheme.
	WebviewInternal,

	/// Product deep-link target.
	DeepLink,

	/// Event or RPC channel.
	Channel,

	/// Served by an extension file-system or text-content provider.
	ExtensionOwned,
}

/// Whether `Row` declares `Capability`.
pub fn Has(Row:&super::Row::Row, Capability:SchemeCapabilityEnum) -> bool {

	Row.Capabilities.iter().any(|Each| *Each == Capability)
}

/// Whether `Scheme` is an external-open scheme.
pub fn ExternalOpen(Scheme:&str) -> bool {

	super::Table::Rows.iter().any(|Each| {
		Each.Match == super::Row::Match::Exact
			&& Each.Scheme == Scheme
			&& Has(Each, SchemeCapabilityEnum::ExternalOpen)
	})
}

/// Whether `Scheme` may be handed to the platform opener by the shared
/// external-open dispatch (external-open schemes, product deep links and
/// custom extension/fallback schemes; internal file, channel and webview
/// schemes are refused).
pub fn OpenExternal(Scheme:&str) -> bool {

	if !super::Validate::SchemeSyntax(Scheme) {
		return false;
	}

	matches!(
		super::Find::Fn(Scheme).Family,

		super::Row::Family::External
			| super::Row::Family::Product
			| super::Row::Family::Custom
	)
}
