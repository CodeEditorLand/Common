//! # WindBridge::Redirects: the Wind swallowed-method redirect schema and its instances
//!
//! ## Contract
//!
//! - `Row`: typed row of one redirect edge: `Pattern` (method or prefix),
//!   `Target` (wire method or prefix), closed `Kind` (`Exact` or `Prefix`),
//!   closed `Transport` (`MountainIPCInvoke` or `DispatchFrontendCommand`) and
//!   closed `Argument` (`Array` or `UnwrapSingleObject`).
//! - `WindBridgeRedirectSchema`: the canonical `Common::Notice::Kind` subject
//!   carrying the typed redirect row (`Body = Row`), name `WindBridgeRedirect`
//!   and declared columns.
//! - `WindBridgeRedirect` = `Common::Notice::Row<WindBridgeRedirectSchema>`
//!   (one canonical Container/Notice row); `Rows()` returns the 23 authored
//!   instances in registration order: the 6 forwarded families, the 4 dialog
//!   mappings, the 2 status-bar message rows, the 8 status-bar mappings, the
//!   `statusbar:` prefix fallback and the 2 theme-alias prefixes; `Validate()`
//!   refuses duplicate patterns, empty fields and malformed prefix rows.
//! - Dialog patterns and targets read `Common::IPC::Channel::Wire` constants;
//!   the bare `showOpenDialog`/`showSaveDialog` and family patterns are the
//!   `IPC::Channel::Route::Swallow` rows. Dialog targets align with the
//!   EffectClaim keys (`UserInterface` domain,
//!   `ShowOpenDialog`/`ShowSaveDialog` methods); status-bar targets are
//!   Mountain effect-router commands that are not EffectClaim rows, and the
//!   theme aliases are prefix forwarding policy, not EffectClaims.
//! - `MUST` stay the single owner of the Wind redirect edges: the generated
//!   `Element/Wind/Source/Shim/Generated/ServiceRedirects.ts` projection is
//!   rendered by Maintain Codegen WindBridge; no hand map lives in Wind.
//!
//! ## Limits
//!
//! - In-memory typed Container/Notice rows only; Maintain Codegen WindBridge
//!   owns the TypeScript rendering, Wind's `ServiceRedirects` owns the
//!   invocation mechanics and Mountain owns the target handlers.

// Whether a redirect pattern is an exact method or a prefix.
Carrier::Define_Closed_Module!(RedirectKind, Exact, Prefix);

// The transport that answers one redirect row.
Carrier::Define_Closed_Module!(
	RedirectTransport,
	MountainIPCInvoke,
	DispatchFrontendCommand
);

// How one redirect row passes its parameter array.
Carrier::Define_Closed_Module!(RedirectArgument, Array, UnwrapSingleObject);

/// Typed row of the Wind swallowed-method redirect schema.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
	/// Swallowed method or method prefix.
	pub Pattern: &'static str,

	/// Target wire method or prefix.
	pub Target: &'static str,

	/// Exact or prefix matching.
	pub Kind: RedirectKind::Enum,

	/// Transport that answers the redirect.
	pub Transport: RedirectTransport::Enum,

	/// Parameter-array handling for the redirect.
	pub Argument: RedirectArgument::Enum,
}

crate::Define_Notice_Kind!(
	WindBridgeRedirectSchema,
	"WindBridgeRedirect",
	Row,
	Columns = ["ID", "Pattern", "Target", "Kind", "Transport", "Argument"]
);

/// The single canonical Container/Notice row of the Wind redirect schema.
pub type WindBridgeRedirect = Notice::Row<WindBridgeRedirectSchema>;

/// Builds one redirect instance with its canonical
/// `WindBridge/Redirect/<Pattern>` identity.
fn Build_Redirect(
	Pattern: &'static str,

	Target: &'static str,

	Kind: RedirectKind::Enum,

	Transport: RedirectTransport::Enum,

	Argument: RedirectArgument::Enum,
) -> WindBridgeRedirect {
	WindBridgeRedirect::From_Body(
		format!("WindBridge/Redirect/{Pattern}"),
		Row { Pattern, Target, Kind, Transport, Argument },
	)
}

/// The 23 canonical Wind redirect instances in registration order.
pub fn Rows() -> Vec<WindBridgeRedirect> {
	vec![
		Build_Redirect(
			"configuration:",
			"configuration:",
			RedirectKind::Enum::Prefix,
			RedirectTransport::Enum::MountainIPCInvoke,
			RedirectArgument::Enum::Array,
		),
		Build_Redirect(
			"keybinding:",
			"keybinding:",
			RedirectKind::Enum::Prefix,
			RedirectTransport::Enum::MountainIPCInvoke,
			RedirectArgument::Enum::Array,
		),
		Build_Redirect(
			"notification:",
			"notification:",
			RedirectKind::Enum::Prefix,
			RedirectTransport::Enum::MountainIPCInvoke,
			RedirectArgument::Enum::Array,
		),
		Build_Redirect(
			"product:",
			"product:",
			RedirectKind::Enum::Prefix,
			RedirectTransport::Enum::MountainIPCInvoke,
			RedirectArgument::Enum::Array,
		),
		Build_Redirect(
			"extensionGallery:",
			"extensionGallery:",
			RedirectKind::Enum::Prefix,
			RedirectTransport::Enum::MountainIPCInvoke,
			RedirectArgument::Enum::Array,
		),
		Build_Redirect(
			"extensionsGallery:",
			"extensionsGallery:",
			RedirectKind::Enum::Prefix,
			RedirectTransport::Enum::MountainIPCInvoke,
			RedirectArgument::Enum::Array,
		),
		Build_Redirect(
			Channel::Wire::DialogShowOpenDialog,
			Channel::Wire::UserInterfaceShowOpenDialog,
			RedirectKind::Enum::Exact,
			RedirectTransport::Enum::MountainIPCInvoke,
			RedirectArgument::Enum::Array,
		),
		Build_Redirect(
			Channel::Wire::DialogShowSaveDialog,
			Channel::Wire::UserInterfaceShowSaveDialog,
			RedirectKind::Enum::Exact,
			RedirectTransport::Enum::MountainIPCInvoke,
			RedirectArgument::Enum::Array,
		),
		Build_Redirect(
			"showOpenDialog",
			Channel::Wire::UserInterfaceShowOpenDialog,
			RedirectKind::Enum::Exact,
			RedirectTransport::Enum::MountainIPCInvoke,
			RedirectArgument::Enum::Array,
		),
		Build_Redirect(
			"showSaveDialog",
			Channel::Wire::UserInterfaceShowSaveDialog,
			RedirectKind::Enum::Exact,
			RedirectTransport::Enum::MountainIPCInvoke,
			RedirectArgument::Enum::Array,
		),
		Build_Redirect(
			"$setStatusBarMessage",
			"$setStatusBarMessage",
			RedirectKind::Enum::Exact,
			RedirectTransport::Enum::DispatchFrontendCommand,
			RedirectArgument::Enum::Array,
		),
		Build_Redirect(
			"$disposeStatusBarMessage",
			"$disposeStatusBarMessage",
			RedirectKind::Enum::Exact,
			RedirectTransport::Enum::DispatchFrontendCommand,
			RedirectArgument::Enum::Array,
		),
		Build_Redirect(
			"statusbar:create",
			"$statusBar:set-entry",
			RedirectKind::Enum::Exact,
			RedirectTransport::Enum::DispatchFrontendCommand,
			RedirectArgument::Enum::UnwrapSingleObject,
		),
		Build_Redirect(
			"statusbar:dispose",
			"$statusBar:dispose-entry",
			RedirectKind::Enum::Exact,
			RedirectTransport::Enum::DispatchFrontendCommand,
			RedirectArgument::Enum::UnwrapSingleObject,
		),
		Build_Redirect(
			"statusbar:dispose-entry",
			"$statusBar:dispose-entry",
			RedirectKind::Enum::Exact,
			RedirectTransport::Enum::DispatchFrontendCommand,
			RedirectArgument::Enum::UnwrapSingleObject,
		),
		Build_Redirect(
			"statusbar:dispose-message",
			"$statusBar:dispose-message",
			RedirectKind::Enum::Exact,
			RedirectTransport::Enum::DispatchFrontendCommand,
			RedirectArgument::Enum::UnwrapSingleObject,
		),
		Build_Redirect(
			"statusbar:set",
			"$statusBar:set-entry",
			RedirectKind::Enum::Exact,
			RedirectTransport::Enum::DispatchFrontendCommand,
			RedirectArgument::Enum::UnwrapSingleObject,
		),
		Build_Redirect(
			"statusbar:set-entry",
			"$statusBar:set-entry",
			RedirectKind::Enum::Exact,
			RedirectTransport::Enum::DispatchFrontendCommand,
			RedirectArgument::Enum::UnwrapSingleObject,
		),
		Build_Redirect(
			"statusbar:set-message",
			"$statusBar:set-message",
			RedirectKind::Enum::Exact,
			RedirectTransport::Enum::DispatchFrontendCommand,
			RedirectArgument::Enum::UnwrapSingleObject,
		),
		Build_Redirect(
			"statusbar:update",
			"$statusBar:update",
			RedirectKind::Enum::Exact,
			RedirectTransport::Enum::DispatchFrontendCommand,
			RedirectArgument::Enum::UnwrapSingleObject,
		),
		Build_Redirect(
			"statusbar:",
			"$statusBar:",
			RedirectKind::Enum::Prefix,
			RedirectTransport::Enum::DispatchFrontendCommand,
			RedirectArgument::Enum::UnwrapSingleObject,
		),
		Build_Redirect(
			"theme:",
			"themes:",
			RedirectKind::Enum::Prefix,
			RedirectTransport::Enum::MountainIPCInvoke,
			RedirectArgument::Enum::Array,
		),
		Build_Redirect(
			"workbenchTheme:",
			"themes:",
			RedirectKind::Enum::Prefix,
			RedirectTransport::Enum::MountainIPCInvoke,
			RedirectArgument::Enum::Array,
		),
	]
}

/// Validates every Wind redirect instance.
pub fn Validate() -> Result<(), String> {
	let mut Seen: Vec<&'static str> = Vec::new();

	for Redirect in Rows() {
		if Redirect.Body.Pattern.trim().is_empty() {
			return Err(format!(
				"wind bridge redirect {}: pattern is empty",
				Redirect.NoticeID
			));
		}

		if Redirect.Body.Target.trim().is_empty() {
			return Err(format!(
				"wind bridge redirect {}: target is empty",
				Redirect.NoticeID
			));
		}

		if Redirect.Body.Kind == RedirectKind::Enum::Prefix
			&& !Redirect.Body.Pattern.ends_with(':')
		{
			return Err(format!(
				"wind bridge redirect {}: prefix pattern must end with ':'",
				Redirect.NoticeID
			));
		}

		if Redirect.Body.Kind == RedirectKind::Enum::Prefix
			&& !Redirect.Body.Target.ends_with(':')
		{
			return Err(format!(
				"wind bridge redirect {}: prefix target must end with ':'",
				Redirect.NoticeID
			));
		}

		if Seen.contains(&Redirect.Body.Pattern) {
			return Err(format!(
				"wind bridge redirect {}: duplicate pattern {}",
				Redirect.NoticeID, Redirect.Body.Pattern
			));
		}

		Seen.push(Redirect.Body.Pattern);
	}

	Ok(())
}

use crate::{Notice, Workbench::IPC::Channel};
