//! # Common::URI::Scheme::Table: the authored URI-scheme rows
//!
//! ## Contract
//!
//! - `Rows`: every exact scheme (`file`, `untitled`, `sky`, `cocoon`,
//!   `vscode-remote`, `vscode-userdata`, `vscode-settings`,
//!   `vscode-notebook-cell`, `vscode-webview`, `vscode-webview-resource`,
//!   `vscode-resource`, `vscode-file`, `vscode`, `webview-panel`, `fcd`,
//!   `land`, `fiddee`, the webview built-ins `tauri`, `asset`, `ipc`, `data`,
//!   `blob`, `about`, the external-open schemes `http`, `https`, `mailto`,
//!   `ftp`, `ftps`, `tel`, `callto`, `sms`, `ssh`, `slack`, `teams`, `zoommtg`,
//!   `x-github-client`, `github-windows`, `vsls`, and the extension schemes
//!   `git`, `inmemory`), the `vscode-*` prefix row and the `Custom` fallback
//!   row.
//! - Each row declares its authority/path rule, handler owner, capabilities,
//!   allowed ingress `Origin` values and webview navigation policy.
//! - `MUST` pass `Validate::Table`; duplicate symbols or exact schemes,
//!   malformed patterns, unknown origins and missing/duplicate fallbacks are
//!   refused.
//!
//! ## Limits
//!
//! - Dynamic product schemes (the `ProductURLProtocol` value) are not rows;
//!   `ResolveURIScheme` validates them through `Validate::SchemeSyntax`.
//! - Runtime file-system/text-content provider handles remain Mountain state;
//!   the `Custom` row names their owner only.

const AllOrigins: &[&str] = &["extHost", "wind", "mountain", "test", "native"];

const InternalOrigins: &[&str] = &["wind", "mountain", "test", "native"];

const RendererOrigins: &[&str] = &["wind", "mountain", "test"];

const NativeOrigins: &[&str] = &["native", "mountain"];

const FileCapabilities: &[Capability] = &[
	Capability::Read,
	Capability::Write,
	Capability::Hierarchical,
	Capability::Document,
];

const DocumentCapabilities: &[Capability] =
	&[Capability::Read, Capability::Write, Capability::Document];

const HierarchicalCapabilities: &[Capability] =
	&[Capability::Read, Capability::Write, Capability::Hierarchical];

const ChannelCapabilities: &[Capability] = &[Capability::Channel];

const WebviewHostCapabilities: &[Capability] =
	&[Capability::WebviewHost, Capability::Read];

const WebviewResourceCapabilities: &[Capability] =
	&[Capability::WebviewResource, Capability::Read];

const WebviewAssetCapabilities: &[Capability] =
	&[Capability::WebviewAsset, Capability::Read];

const WebviewInternalCapabilities: &[Capability] =
	&[Capability::WebviewInternal];

const WebviewPanelCapabilities: &[Capability] =
	&[Capability::WebviewHost, Capability::Document];

const ExternalOpenCapabilities: &[Capability] = &[Capability::ExternalOpen];

const DeepLinkCapabilities: &[Capability] = &[Capability::DeepLink];

const GitCapabilities: &[Capability] =
	&[Capability::Read, Capability::Document, Capability::ExtensionOwned];

const InMemoryCapabilities: &[Capability] =
	&[Capability::Read, Capability::Document, Capability::ExtensionOwned];

const CustomCapabilities: &[Capability] = &[
	Capability::Read,
	Capability::Write,
	Capability::Document,
	Capability::ExtensionOwned,
];

const DocumentOnlyCapabilities: &[Capability] = &[Capability::Document];

/// The one authored URI-scheme table.
pub const Rows: &[Row] = &[
	Row {
		Scheme: "file",

		Symbol: "File",

		Family: Family::File,

		Match: Match::Exact,

		Authority: Authority::Optional,

		Path: PathRule::Absolute,

		Owner: "Mountain/FileSystem",

		Capabilities: FileCapabilities,

		Origins: AllOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: true,

		Docs: "Local disk file; optional UNC authority and an absolute drive or root path.",
	},
	Row {
		Scheme: "untitled",

		Symbol: "Untitled",

		Family: Family::Untitled,

		Match: Match::Exact,

		Authority: Authority::Forbidden,

		Path: PathRule::Opaque,

		Owner: "Mountain/DocumentProvider (Cocoon untitled model)",

		Capabilities: DocumentCapabilities,

		Origins: AllOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "In-memory untitled document; no authority and an opaque document name.",
	},
	Row {
		Scheme: "sky",

		Symbol: "Sky",

		Family: Family::Sky,

		Match: Match::Exact,

		Authority: Authority::Optional,

		Path: PathRule::Any,

		Owner: "Sky/Bridge",

		Capabilities: ChannelCapabilities,

		Origins: InternalOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "Renderer event channel; optional category authority and any channel path.",
	},
	Row {
		Scheme: "cocoon",

		Symbol: "Cocoon",

		Family: Family::Cocoon,

		Match: Match::Exact,

		Authority: Authority::Forbidden,

		Path: PathRule::Any,

		Owner: "Cocoon/ReverseRPC",

		Capabilities: ChannelCapabilities,

		Origins: InternalOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "Extension-host RPC channel; no authority and an opaque method path.",
	},
	Row {
		Scheme: "vscode-remote",

		Symbol: "VSCodeRemote",

		Family: Family::VSCode,

		Match: Match::Exact,

		Authority: Authority::Required,

		Path: PathRule::Absolute,

		Owner: "Mountain/Workspace (remote authority)",

		Capabilities: FileCapabilities,

		Origins: AllOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "Remote workspace resource; the authority names the remote host and the path is absolute.",
	},
	Row {
		Scheme: "vscode-userdata",

		Symbol: "VSCodeUserData",

		Family: Family::VSCode,

		Match: Match::Exact,

		Authority: Authority::Forbidden,

		Path: PathRule::Absolute,

		Owner: "Mountain/UserData",

		Capabilities: HierarchicalCapabilities,

		Origins: RendererOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "User-data settings resource; no authority and an absolute profile path.",
	},
	Row {
		Scheme: "vscode-settings",

		Symbol: "VSCodeSettings",

		Family: Family::VSCode,

		Match: Match::Exact,

		Authority: Authority::Forbidden,

		Path: PathRule::Absolute,

		Owner: "Mountain/Settings",

		Capabilities: DocumentCapabilities,

		Origins: RendererOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "Settings editor resource; no authority and an absolute path.",
	},
	Row {
		Scheme: "vscode-notebook-cell",

		Symbol: "VSCodeNotebookCell",

		Family: Family::VSCode,

		Match: Match::Exact,

		Authority: Authority::Forbidden,

		Path: PathRule::Any,

		Owner: "Mountain/NotebookProvider",

		Capabilities: DocumentOnlyCapabilities,

		Origins: AllOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "Notebook cell resource; no authority and a notebook cell path.",
	},
	Row {
		Scheme: "vscode-webview",

		Symbol: "VSCodeWebview",

		Family: Family::Webview,

		Match: Match::Exact,

		Authority: Authority::Required,

		Path: PathRule::Absolute,

		Owner: "Mountain/WebviewSchemeHandler",

		Capabilities: WebviewHostCapabilities,

		Origins: RendererOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "Webview host page; the authority names the webview and the path is an absolute shell asset.",
	},
	Row {
		Scheme: "vscode-webview-resource",

		Symbol: "VSCodeWebviewResource",

		Family: Family::Webview,

		Match: Match::Exact,

		Authority: Authority::Required,

		Path: PathRule::Absolute,

		Owner: "Mountain/WebviewSchemeHandler",

		Capabilities: WebviewResourceCapabilities,

		Origins: RendererOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "Webview resource proxy; the authority is ignored and the path maps to vscode-file.",
	},
	Row {
		Scheme: "vscode-resource",

		Symbol: "VSCodeResource",

		Family: Family::Webview,

		Match: Match::Exact,

		Authority: Authority::Required,

		Path: PathRule::Absolute,

		Owner: "Mountain/WebviewSchemeHandler",

		Capabilities: WebviewResourceCapabilities,

		Origins: RendererOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "Legacy webview resource scheme; same handling as vscode-webview-resource.",
	},
	Row {
		Scheme: "vscode-file",

		Symbol: "VSCodeFile",

		Family: Family::Webview,

		Match: Match::Exact,

		Authority: Authority::Required,

		Path: PathRule::Absolute,

		Owner: "Mountain/VSCodeFileSchemeHandler",

		Capabilities: WebviewAssetCapabilities,

		Origins: RendererOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "Workbench shell asset; the authority is vscode-app and the path is an absolute embedded asset.",
	},
	Row {
		Scheme: "vscode",

		Symbol: "VSCode",

		Family: Family::Product,

		Match: Match::Exact,

		Authority: Authority::Optional,

		Path: PathRule::Any,

		Owner: "OS/DeepLink + Mountain",

		Capabilities: DeepLinkCapabilities,

		Origins: AllOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "VS Code deep-link scheme; optional authority and any target path.",
	},
	Row {
		Scheme: "webview-panel",

		Symbol: "WebviewPanel",

		Family: Family::Webview,

		Match: Match::Exact,

		Authority: Authority::Optional,

		Path: PathRule::Any,

		Owner: "Mountain/WebviewProvider",

		Capabilities: WebviewPanelCapabilities,

		Origins: AllOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "Webview panel resource; optional authority and any path.",
	},
	Row {
		Scheme: "fcd",

		Symbol: "Fcd",

		Family: Family::Product,

		Match: Match::Exact,

		Authority: Authority::Optional,

		Path: PathRule::Any,

		Owner: "Mountain/LandSchemeHandler",

		Capabilities: DeepLinkCapabilities,

		Origins: NativeOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "Land localhost service scheme registered by the Tauri window builder.",
	},
	Row {
		Scheme: "land",

		Symbol: "Land",

		Family: Family::Product,

		Match: Match::Exact,

		Authority: Authority::Optional,

		Path: PathRule::Any,

		Owner: "OS/DeepLink + Mountain",

		Capabilities: DeepLinkCapabilities,

		Origins: NativeOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "Land product deep-link scheme.",
	},
	Row {
		Scheme: "fiddee",

		Symbol: "Fiddee",

		Family: Family::Product,

		Match: Match::Exact,

		Authority: Authority::Optional,

		Path: PathRule::Any,

		Owner: "OS/DeepLink + Mountain",

		Capabilities: DeepLinkCapabilities,

		Origins: NativeOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "Fiddee product deep-link scheme.",
	},
	Row {
		Scheme: "tauri",

		Symbol: "Tauri",

		Family: Family::Webview,

		Match: Match::Exact,

		Authority: Authority::Optional,

		Path: PathRule::Any,

		Owner: "Tauri/Webview",

		Capabilities: WebviewInternalCapabilities,

		Origins: RendererOrigins,

		Navigation: Navigation::Allow,

		Reserved: true,

		Docs: "Tauri internal webview scheme; always allowed for webview navigation.",
	},
	Row {
		Scheme: "asset",

		Symbol: "Asset",

		Family: Family::Webview,

		Match: Match::Exact,

		Authority: Authority::Optional,

		Path: PathRule::Any,

		Owner: "Tauri/Webview",

		Capabilities: WebviewInternalCapabilities,

		Origins: RendererOrigins,

		Navigation: Navigation::Allow,

		Reserved: true,

		Docs: "Tauri embedded asset scheme; always allowed for webview navigation.",
	},
	Row {
		Scheme: "ipc",

		Symbol: "IPC",

		Family: Family::Webview,

		Match: Match::Exact,

		Authority: Authority::Optional,

		Path: PathRule::Any,

		Owner: "Tauri/Webview",

		Capabilities: WebviewInternalCapabilities,

		Origins: RendererOrigins,

		Navigation: Navigation::Allow,

		Reserved: true,

		Docs: "Tauri IPC scheme; always allowed for webview navigation.",
	},
	Row {
		Scheme: "data",

		Symbol: "Data",

		Family: Family::Webview,

		Match: Match::Exact,

		Authority: Authority::Optional,

		Path: PathRule::Any,

		Owner: "Tauri/Webview",

		Capabilities: WebviewInternalCapabilities,

		Origins: RendererOrigins,

		Navigation: Navigation::Allow,

		Reserved: true,

		Docs: "Data URL scheme; always allowed for webview navigation.",
	},
	Row {
		Scheme: "blob",

		Symbol: "Blob",

		Family: Family::Webview,

		Match: Match::Exact,

		Authority: Authority::Optional,

		Path: PathRule::Any,

		Owner: "Tauri/Webview",

		Capabilities: WebviewInternalCapabilities,

		Origins: RendererOrigins,

		Navigation: Navigation::Allow,

		Reserved: true,

		Docs: "Blob URL scheme; always allowed for webview navigation.",
	},
	Row {
		Scheme: "about",

		Symbol: "About",

		Family: Family::Webview,

		Match: Match::Exact,

		Authority: Authority::Optional,

		Path: PathRule::Any,

		Owner: "Tauri/Webview",

		Capabilities: WebviewInternalCapabilities,

		Origins: RendererOrigins,

		Navigation: Navigation::Allow,

		Reserved: true,

		Docs: "About URL scheme; always allowed for webview navigation.",
	},
	Row {
		Scheme: "http",

		Symbol: "HTTP",

		Family: Family::External,

		Match: Match::Exact,

		Authority: Authority::Required,

		Path: PathRule::Any,

		Owner: "OS/PlatformOpener",

		Capabilities: ExternalOpenCapabilities,

		Origins: AllOrigins,

		Navigation: Navigation::LoopbackOnly,

		Reserved: true,

		Docs: "HTTP URL opened by the OS; webview navigation only to loopback hosts.",
	},
	Row {
		Scheme: "https",

		Symbol: "HTTPS",

		Family: Family::External,

		Match: Match::Exact,

		Authority: Authority::Required,

		Path: PathRule::Any,

		Owner: "OS/PlatformOpener",

		Capabilities: ExternalOpenCapabilities,

		Origins: AllOrigins,

		Navigation: Navigation::LoopbackOnly,

		Reserved: true,

		Docs: "HTTPS URL opened by the OS; webview navigation only to loopback hosts.",
	},
	Row {
		Scheme: "mailto",

		Symbol: "Mailto",

		Family: Family::External,

		Match: Match::Exact,

		Authority: Authority::Forbidden,

		Path: PathRule::Any,

		Owner: "OS/PlatformOpener",

		Capabilities: ExternalOpenCapabilities,

		Origins: AllOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "Mailto URL opened by the OS.",
	},
	Row {
		Scheme: "ftp",

		Symbol: "FTP",

		Family: Family::External,

		Match: Match::Exact,

		Authority: Authority::Required,

		Path: PathRule::Any,

		Owner: "OS/PlatformOpener",

		Capabilities: ExternalOpenCapabilities,

		Origins: AllOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "FTP URL opened by the OS.",
	},
	Row {
		Scheme: "ftps",

		Symbol: "FTPS",

		Family: Family::External,

		Match: Match::Exact,

		Authority: Authority::Required,

		Path: PathRule::Any,

		Owner: "OS/PlatformOpener",

		Capabilities: ExternalOpenCapabilities,

		Origins: AllOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "FTPS URL opened by the OS.",
	},
	Row {
		Scheme: "tel",

		Symbol: "Tel",

		Family: Family::External,

		Match: Match::Exact,

		Authority: Authority::Forbidden,

		Path: PathRule::Any,

		Owner: "OS/PlatformOpener",

		Capabilities: ExternalOpenCapabilities,

		Origins: AllOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "Telephone URL opened by the OS.",
	},
	Row {
		Scheme: "callto",

		Symbol: "Callto",

		Family: Family::External,

		Match: Match::Exact,

		Authority: Authority::Forbidden,

		Path: PathRule::Any,

		Owner: "OS/PlatformOpener",

		Capabilities: ExternalOpenCapabilities,

		Origins: AllOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "Callto URL opened by the OS.",
	},
	Row {
		Scheme: "sms",

		Symbol: "Sms",

		Family: Family::External,

		Match: Match::Exact,

		Authority: Authority::Forbidden,

		Path: PathRule::Any,

		Owner: "OS/PlatformOpener",

		Capabilities: ExternalOpenCapabilities,

		Origins: AllOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "SMS URL opened by the OS.",
	},
	Row {
		Scheme: "ssh",

		Symbol: "SSH",

		Family: Family::External,

		Match: Match::Exact,

		Authority: Authority::Optional,

		Path: PathRule::Any,

		Owner: "OS/PlatformOpener",

		Capabilities: ExternalOpenCapabilities,

		Origins: AllOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "SSH URL opened by the OS.",
	},
	Row {
		Scheme: "slack",

		Symbol: "Slack",

		Family: Family::External,

		Match: Match::Exact,

		Authority: Authority::Optional,

		Path: PathRule::Any,

		Owner: "OS/PlatformOpener",

		Capabilities: ExternalOpenCapabilities,

		Origins: AllOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "Slack URL opened by the OS.",
	},
	Row {
		Scheme: "teams",

		Symbol: "Teams",

		Family: Family::External,

		Match: Match::Exact,

		Authority: Authority::Optional,

		Path: PathRule::Any,

		Owner: "OS/PlatformOpener",

		Capabilities: ExternalOpenCapabilities,

		Origins: AllOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "Teams URL opened by the OS.",
	},
	Row {
		Scheme: "zoommtg",

		Symbol: "Zoommtg",

		Family: Family::External,

		Match: Match::Exact,

		Authority: Authority::Optional,

		Path: PathRule::Any,

		Owner: "OS/PlatformOpener",

		Capabilities: ExternalOpenCapabilities,

		Origins: AllOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "Zoom meeting URL opened by the OS.",
	},
	Row {
		Scheme: "x-github-client",

		Symbol: "XGitHubClient",

		Family: Family::External,

		Match: Match::Exact,

		Authority: Authority::Optional,

		Path: PathRule::Any,

		Owner: "OS/PlatformOpener",

		Capabilities: ExternalOpenCapabilities,

		Origins: AllOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "GitHub Desktop client URL opened by the OS.",
	},
	Row {
		Scheme: "github-windows",

		Symbol: "GitHubWindows",

		Family: Family::External,

		Match: Match::Exact,

		Authority: Authority::Optional,

		Path: PathRule::Any,

		Owner: "OS/PlatformOpener",

		Capabilities: ExternalOpenCapabilities,

		Origins: AllOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "GitHub Windows client URL opened by the OS.",
	},
	Row {
		Scheme: "vsls",

		Symbol: "Vsls",

		Family: Family::External,

		Match: Match::Exact,

		Authority: Authority::Optional,

		Path: PathRule::Any,

		Owner: "OS/PlatformOpener",

		Capabilities: ExternalOpenCapabilities,

		Origins: AllOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "VS Live Share URL opened by the OS.",
	},
	Row {
		Scheme: "git",

		Symbol: "Git",

		Family: Family::Custom,

		Match: Match::Exact,

		Authority: Authority::Forbidden,

		Path: PathRule::Any,

		Owner: "Git extension/Cocoon FileSystemProvider",

		Capabilities: GitCapabilities,

		Origins: AllOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "Git extension resource; no authority and any revision path.",
	},
	Row {
		Scheme: "inmemory",

		Symbol: "InMemory",

		Family: Family::Custom,

		Match: Match::Exact,

		Authority: Authority::Optional,

		Path: PathRule::Any,

		Owner: "Cocoon/ExtensionHost",

		Capabilities: InMemoryCapabilities,

		Origins: AllOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "In-memory extension-host resource; optional authority and any path.",
	},
	Row {
		Scheme: "vscode-*",

		Symbol: "VSCodeFamily",

		Family: Family::VSCode,

		Match: Match::Prefix,

		Authority: Authority::Optional,

		Path: PathRule::Any,

		Owner: "Mountain/VS Code workbench",

		Capabilities: DocumentOnlyCapabilities,

		Origins: AllOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "Any other vscode-* workbench resource; optional authority and any path.",
	},
	Row {
		Scheme: "*",

		Symbol: "Custom",

		Family: Family::Custom,

		Match: Match::Fallback,

		Authority: Authority::Optional,

		Path: PathRule::Any,

		Owner: "Extension/FileSystemProvider (Cocoon/Mountain registry)",

		Capabilities: CustomCapabilities,

		Origins: AllOrigins,

		Navigation: Navigation::CustomRegistered,

		Reserved: false,

		Docs: "Any other syntactically valid scheme is served by the extension provider registry or the OS opener.",
	},
];

use super::{
	Capability::SchemeCapabilityEnum as Capability,
	Row::{Authority, Family, Match, Navigation, PathRule, Row},
};
