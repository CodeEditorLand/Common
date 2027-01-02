//! # IPC::Channel::Route::Pinned: channel prefixes pinned to Mountain regardless of tier

/// Prefixes pinned to Mountain regardless of the configured capability tier:
/// native window, OS dialogs, clipboard/environment paths and zoom are served
/// by Mountain's Rust/Tauri side; Cocoon is headless and answers `null` for
/// them. The single authored owner: Wind's `_IsMountainOwnedRoute.ts` consumes
/// the generated `ChannelRouteMountainOwned` mirror and Maintain's KnowledgeDCE
/// `RouteDispatch` projection reads this constant directly.
// Generated from Common::IPC::Descriptor::Table::Routes() by Maintain Codegen Sync; do not edit rows by hand.
pub const Const: &[&str] = &[
	("dialog"),
	("nativeDialog"),
	("nativeHost"),
	("window"),
];
