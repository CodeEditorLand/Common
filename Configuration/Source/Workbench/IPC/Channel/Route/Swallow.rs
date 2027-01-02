//! # IPC::Channel::Route::Swallow: provider policy rows

/// `(Channel, Kind, Owner)` provider policy rows: the channel or channel
/// prefix the renderer swallows, the provider kind (`Native` or
/// `Discard`) and the Element or service that serves it. `Derive::Provider`
/// projects these rows into the store's provider defaults; this table is
/// the single declaration, never repeated by hand.
// Generated from Common::IPC::Descriptor::Table::Routes() by Maintain Codegen Sync; do not edit rows by hand.
pub const Const: &[(&str, &str, &str)] = &[
	("statusbar:set", "Native", "Wind"),
	("telemetry:*", "Discard", "Wind"),
	("MountainIPCInvoke", "Native", "Mountain"),
	("statusbar:", "Native", "Wind"),
	("$setStatusBarMessage", "Native", "Wind"),
	("$disposeStatusBarMessage", "Native", "Wind"),
	("scm:", "Native", "Cocoon"),
	("$scm:", "Native", "Cocoon"),
	("search:", "Native", "Mountain"),
	("workspace:find", "Native", "Mountain"),
	("terminal:", "Native", "Mountain"),
	("output:", "Native", "Mountain"),
	("sky:output", "Native", "Mountain"),
	("file:read", "Native", "Mountain"),
	("file:write", "Native", "Mountain"),
	("file:stat", "Native", "Mountain"),
	("file:delete", "Native", "Mountain"),
	("file:mkdir", "Native", "Mountain"),
	("file:readdir", "Native", "Mountain"),
	("file:cloneFile", "Native", "Mountain"),
	("file:copy", "Native", "Mountain"),
	("file:exists", "Native", "Mountain"),
	("file:move", "Native", "Mountain"),
	("file:realpath", "Native", "Mountain"),
	("file:rename", "Native", "Mountain"),
	("file:readFile", "Native", "Mountain"),
	("file:writeFile", "Native", "Mountain"),
	("notification:", "Native", "Wind"),
	("dialog:", "Native", "Mountain"),
	("showOpenDialog", "Native", "Mountain"),
	("showSaveDialog", "Native", "Mountain"),
	("quickInput:", "Native", "Wind"),
	("quickpick:", "Native", "Wind"),
	("keybinding:", "Native", "Wind"),
	("theme:", "Native", "Wind"),
	("workbenchTheme:", "Native", "Wind"),
	("configuration:", "Native", "Wind"),
	("telemetry:", "Discard", "Wind"),
	("extensionsGallery:", "Native", "Wind"),
	("extensionGallery:", "Native", "Wind"),
	("product:", "Native", "Mountain"),
];
