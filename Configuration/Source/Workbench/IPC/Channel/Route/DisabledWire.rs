//! # IPC::Channel::Route::DisabledWire: typed disable rows for Land IPC wires with no host action
//!
//! ## Contract
//!
//! - `Const`: `(Wire, Reason)` rows for every Common IPC wire that Mountain
//!   explicitly does not serve. Each row is an owned decision with a closed
//!   reason from `WIRE_DISABLE_REASONS` in the Maintain wire-owner generator.
//! - `MUST` name a wire from `Common::IPC::Channel::Enum` and keep every row
//!   unique; the wire-ownership gate refuses an unknown wire, an unknown
//!   reason, an ack-only Mountain dispatch arm (the explicit typed disable row
//!   replaces the arm) and any wire with neither a handler, a dispatch arm nor
//!   a row here.
//! - `MUST` be the single declaration: Mountain runtime dispatch acknowledges a
//!   row through `Invoke::DisabledWire::Fn` with the row's reason, and the
//!   generated `WIRE_OWNERS` rows carry `Disabled` plus this reason; no hand
//!   no-op arm exists for a row.
//!
//! ## Limits
//!
//! - Disabled means the wire is not served by Mountain; a tier-gated family
//!   whose configured tier routes to Node still forwards to Cocoon before this
//!   row is consulted.

/// `(Wire, Reason)` typed disable rows for Land IPC wires with no host action.
// Generated from Common::IPC::Descriptor::Table::Routes() by Maintain Codegen Sync; do not edit rows by hand.
pub const Const: &[(&str, &str)] = &[
	("browserView:closeDevTools", "NoEmbeddedBrowserView"),
	("browserView:openDevTools", "NoEmbeddedBrowserView"),
	("browserView:updateWindowConfiguration", "NoEmbeddedBrowserView"),
	("commands:onDidExecuteCommand", "RendererOwnedCommandRegistry"),
	("commands:onDidRegisterCommand", "RendererOwnedCommandRegistry"),
	("commands:registerCommand", "RendererOwnedCommandRegistry"),
	("commands:unregisterCommand", "RendererOwnedCommandRegistry"),
	("configuration:onDidChange", "RendererOwnedNotification"),
	("meteredConnection:SetIsBrowserConnectionMetered", "NoMeteredConnectionHost"),
	("scm:setActiveProvider", "RendererOwnedSelection"),
	("storage:close", "ClientOwnedDispose"),
	("update:setEarlyStagingDefault", "NoUpdateBackingFeed"),
	("update:setInternalOrg", "NoUpdateBackingFeed"),
	("workspaces:onDidChangeWorkspaceFolders", "RendererOwnedNotification"),
	("workspaces:onDidChangeWorkspaceName", "RendererOwnedNotification"),
];
