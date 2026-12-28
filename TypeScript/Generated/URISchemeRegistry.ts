/**
 * # URISchemeRegistry: generated URI-scheme, authority/path, handler and origin policy table
 *
 * Projected from `Common::URI::Scheme::Table` by `Maintain Codegen URISchemeRegistry`.
 * Do not edit by hand.
 */

export type URISchemeFamily =
	| "File"
	| "Untitled"
	| "Sky"
	| "Cocoon"
	| "VSCode"
	| "Webview"
	| "External"
	| "Product"
	| "Custom";

export type URISchemeMatch = "Exact" | "Prefix" | "Fallback";

export type URISchemeAuthority = "Forbidden" | "Optional" | "Required";

export type URISchemePath = "Any" | "Absolute" | "Opaque";

export type URISchemeCapability =
	| "Read"
	| "Write"
	| "Hierarchical"
	| "Document"
	| "ExternalOpen"
	| "WebviewHost"
	| "WebviewResource"
	| "WebviewAsset"
	| "WebviewInternal"
	| "DeepLink"
	| "Channel"
	| "ExtensionOwned";

export type URISchemeOrigin = "extHost" | "wind" | "mountain" | "test" | "native";

export type URISchemeNavigation = "Allow" | "LoopbackOnly" | "CustomRegistered";

export interface URISchemeRow {
	readonly Scheme: string;

	readonly Symbol: string;

	readonly Family: URISchemeFamily;

	readonly Match: URISchemeMatch;

	readonly Authority: URISchemeAuthority;

	readonly Path: URISchemePath;

	readonly Owner: string;

	readonly Capabilities: readonly URISchemeCapability[];

	readonly Origins: readonly URISchemeOrigin[];

	readonly Navigation: URISchemeNavigation;

	readonly Reserved: boolean;

	readonly Docs: string;
}

export const URISchemes: readonly URISchemeRow[] = [
	{ Scheme: "file", Symbol: "File", Family: "File", Match: "Exact", Authority: "Optional", Path: "Absolute", Owner: "Mountain/FileSystem", Capabilities: ["Read", "Write", "Hierarchical", "Document"], Origins: ["extHost", "wind", "mountain", "test", "native"], Navigation: "CustomRegistered", Reserved: true, Docs: "Local disk file; optional UNC authority and an absolute drive or root path." },
	{ Scheme: "untitled", Symbol: "Untitled", Family: "Untitled", Match: "Exact", Authority: "Forbidden", Path: "Opaque", Owner: "Mountain/DocumentProvider (Cocoon untitled model)", Capabilities: ["Read", "Write", "Document"], Origins: ["extHost", "wind", "mountain", "test", "native"], Navigation: "CustomRegistered", Reserved: false, Docs: "In-memory untitled document; no authority and an opaque document name." },
	{ Scheme: "sky", Symbol: "Sky", Family: "Sky", Match: "Exact", Authority: "Optional", Path: "Any", Owner: "Sky/Bridge", Capabilities: ["Channel"], Origins: ["wind", "mountain", "test", "native"], Navigation: "CustomRegistered", Reserved: false, Docs: "Renderer event channel; optional category authority and any channel path." },
	{ Scheme: "cocoon", Symbol: "Cocoon", Family: "Cocoon", Match: "Exact", Authority: "Forbidden", Path: "Any", Owner: "Cocoon/ReverseRPC", Capabilities: ["Channel"], Origins: ["wind", "mountain", "test", "native"], Navigation: "CustomRegistered", Reserved: false, Docs: "Extension-host RPC channel; no authority and an opaque method path." },
	{ Scheme: "vscode-remote", Symbol: "VSCodeRemote", Family: "VSCode", Match: "Exact", Authority: "Required", Path: "Absolute", Owner: "Mountain/Workspace (remote authority)", Capabilities: ["Read", "Write", "Hierarchical", "Document"], Origins: ["extHost", "wind", "mountain", "test", "native"], Navigation: "CustomRegistered", Reserved: false, Docs: "Remote workspace resource; the authority names the remote host and the path is absolute." },
	{ Scheme: "vscode-userdata", Symbol: "VSCodeUserData", Family: "VSCode", Match: "Exact", Authority: "Forbidden", Path: "Absolute", Owner: "Mountain/UserData", Capabilities: ["Read", "Write", "Hierarchical"], Origins: ["wind", "mountain", "test"], Navigation: "CustomRegistered", Reserved: false, Docs: "User-data settings resource; no authority and an absolute profile path." },
	{ Scheme: "vscode-settings", Symbol: "VSCodeSettings", Family: "VSCode", Match: "Exact", Authority: "Forbidden", Path: "Absolute", Owner: "Mountain/Settings", Capabilities: ["Read", "Write", "Document"], Origins: ["wind", "mountain", "test"], Navigation: "CustomRegistered", Reserved: false, Docs: "Settings editor resource; no authority and an absolute path." },
	{ Scheme: "vscode-notebook-cell", Symbol: "VSCodeNotebookCell", Family: "VSCode", Match: "Exact", Authority: "Forbidden", Path: "Any", Owner: "Mountain/NotebookProvider", Capabilities: ["Document"], Origins: ["extHost", "wind", "mountain", "test", "native"], Navigation: "CustomRegistered", Reserved: false, Docs: "Notebook cell resource; no authority and a notebook cell path." },
	{ Scheme: "vscode-webview", Symbol: "VSCodeWebview", Family: "Webview", Match: "Exact", Authority: "Required", Path: "Absolute", Owner: "Mountain/WebviewSchemeHandler", Capabilities: ["WebviewHost", "Read"], Origins: ["wind", "mountain", "test"], Navigation: "CustomRegistered", Reserved: false, Docs: "Webview host page; the authority names the webview and the path is an absolute shell asset." },
	{ Scheme: "vscode-webview-resource", Symbol: "VSCodeWebviewResource", Family: "Webview", Match: "Exact", Authority: "Required", Path: "Absolute", Owner: "Mountain/WebviewSchemeHandler", Capabilities: ["WebviewResource", "Read"], Origins: ["wind", "mountain", "test"], Navigation: "CustomRegistered", Reserved: false, Docs: "Webview resource proxy; the authority is ignored and the path maps to vscode-file." },
	{ Scheme: "vscode-resource", Symbol: "VSCodeResource", Family: "Webview", Match: "Exact", Authority: "Required", Path: "Absolute", Owner: "Mountain/WebviewSchemeHandler", Capabilities: ["WebviewResource", "Read"], Origins: ["wind", "mountain", "test"], Navigation: "CustomRegistered", Reserved: false, Docs: "Legacy webview resource scheme; same handling as vscode-webview-resource." },
	{ Scheme: "vscode-file", Symbol: "VSCodeFile", Family: "Webview", Match: "Exact", Authority: "Required", Path: "Absolute", Owner: "Mountain/VSCodeFileSchemeHandler", Capabilities: ["WebviewAsset", "Read"], Origins: ["wind", "mountain", "test"], Navigation: "CustomRegistered", Reserved: false, Docs: "Workbench shell asset; the authority is vscode-app and the path is an absolute embedded asset." },
	{ Scheme: "vscode", Symbol: "VSCode", Family: "Product", Match: "Exact", Authority: "Optional", Path: "Any", Owner: "OS/DeepLink + Mountain", Capabilities: ["DeepLink"], Origins: ["extHost", "wind", "mountain", "test", "native"], Navigation: "CustomRegistered", Reserved: false, Docs: "VS Code deep-link scheme; optional authority and any target path." },
	{ Scheme: "webview-panel", Symbol: "WebviewPanel", Family: "Webview", Match: "Exact", Authority: "Optional", Path: "Any", Owner: "Mountain/WebviewProvider", Capabilities: ["WebviewHost", "Document"], Origins: ["extHost", "wind", "mountain", "test", "native"], Navigation: "CustomRegistered", Reserved: false, Docs: "Webview panel resource; optional authority and any path." },
	{ Scheme: "fcd", Symbol: "Fcd", Family: "Product", Match: "Exact", Authority: "Optional", Path: "Any", Owner: "Mountain/LandSchemeHandler", Capabilities: ["DeepLink"], Origins: ["native", "mountain"], Navigation: "CustomRegistered", Reserved: false, Docs: "Land localhost service scheme registered by the Tauri window builder." },
	{ Scheme: "land", Symbol: "Land", Family: "Product", Match: "Exact", Authority: "Optional", Path: "Any", Owner: "OS/DeepLink + Mountain", Capabilities: ["DeepLink"], Origins: ["native", "mountain"], Navigation: "CustomRegistered", Reserved: false, Docs: "Land product deep-link scheme." },
	{ Scheme: "fiddee", Symbol: "Fiddee", Family: "Product", Match: "Exact", Authority: "Optional", Path: "Any", Owner: "OS/DeepLink + Mountain", Capabilities: ["DeepLink"], Origins: ["native", "mountain"], Navigation: "CustomRegistered", Reserved: false, Docs: "Fiddee product deep-link scheme." },
	{ Scheme: "tauri", Symbol: "Tauri", Family: "Webview", Match: "Exact", Authority: "Optional", Path: "Any", Owner: "Tauri/Webview", Capabilities: ["WebviewInternal"], Origins: ["wind", "mountain", "test"], Navigation: "Allow", Reserved: true, Docs: "Tauri internal webview scheme; always allowed for webview navigation." },
	{ Scheme: "asset", Symbol: "Asset", Family: "Webview", Match: "Exact", Authority: "Optional", Path: "Any", Owner: "Tauri/Webview", Capabilities: ["WebviewInternal"], Origins: ["wind", "mountain", "test"], Navigation: "Allow", Reserved: true, Docs: "Tauri embedded asset scheme; always allowed for webview navigation." },
	{ Scheme: "ipc", Symbol: "IPC", Family: "Webview", Match: "Exact", Authority: "Optional", Path: "Any", Owner: "Tauri/Webview", Capabilities: ["WebviewInternal"], Origins: ["wind", "mountain", "test"], Navigation: "Allow", Reserved: true, Docs: "Tauri IPC scheme; always allowed for webview navigation." },
	{ Scheme: "data", Symbol: "Data", Family: "Webview", Match: "Exact", Authority: "Optional", Path: "Any", Owner: "Tauri/Webview", Capabilities: ["WebviewInternal"], Origins: ["wind", "mountain", "test"], Navigation: "Allow", Reserved: true, Docs: "Data URL scheme; always allowed for webview navigation." },
	{ Scheme: "blob", Symbol: "Blob", Family: "Webview", Match: "Exact", Authority: "Optional", Path: "Any", Owner: "Tauri/Webview", Capabilities: ["WebviewInternal"], Origins: ["wind", "mountain", "test"], Navigation: "Allow", Reserved: true, Docs: "Blob URL scheme; always allowed for webview navigation." },
	{ Scheme: "about", Symbol: "About", Family: "Webview", Match: "Exact", Authority: "Optional", Path: "Any", Owner: "Tauri/Webview", Capabilities: ["WebviewInternal"], Origins: ["wind", "mountain", "test"], Navigation: "Allow", Reserved: true, Docs: "About URL scheme; always allowed for webview navigation." },
	{ Scheme: "http", Symbol: "HTTP", Family: "External", Match: "Exact", Authority: "Required", Path: "Any", Owner: "OS/PlatformOpener", Capabilities: ["ExternalOpen"], Origins: ["extHost", "wind", "mountain", "test", "native"], Navigation: "LoopbackOnly", Reserved: true, Docs: "HTTP URL opened by the OS; webview navigation only to loopback hosts." },
	{ Scheme: "https", Symbol: "HTTPS", Family: "External", Match: "Exact", Authority: "Required", Path: "Any", Owner: "OS/PlatformOpener", Capabilities: ["ExternalOpen"], Origins: ["extHost", "wind", "mountain", "test", "native"], Navigation: "LoopbackOnly", Reserved: true, Docs: "HTTPS URL opened by the OS; webview navigation only to loopback hosts." },
	{ Scheme: "mailto", Symbol: "Mailto", Family: "External", Match: "Exact", Authority: "Forbidden", Path: "Any", Owner: "OS/PlatformOpener", Capabilities: ["ExternalOpen"], Origins: ["extHost", "wind", "mountain", "test", "native"], Navigation: "CustomRegistered", Reserved: false, Docs: "Mailto URL opened by the OS." },
	{ Scheme: "ftp", Symbol: "FTP", Family: "External", Match: "Exact", Authority: "Required", Path: "Any", Owner: "OS/PlatformOpener", Capabilities: ["ExternalOpen"], Origins: ["extHost", "wind", "mountain", "test", "native"], Navigation: "CustomRegistered", Reserved: false, Docs: "FTP URL opened by the OS." },
	{ Scheme: "ftps", Symbol: "FTPS", Family: "External", Match: "Exact", Authority: "Required", Path: "Any", Owner: "OS/PlatformOpener", Capabilities: ["ExternalOpen"], Origins: ["extHost", "wind", "mountain", "test", "native"], Navigation: "CustomRegistered", Reserved: false, Docs: "FTPS URL opened by the OS." },
	{ Scheme: "tel", Symbol: "Tel", Family: "External", Match: "Exact", Authority: "Forbidden", Path: "Any", Owner: "OS/PlatformOpener", Capabilities: ["ExternalOpen"], Origins: ["extHost", "wind", "mountain", "test", "native"], Navigation: "CustomRegistered", Reserved: false, Docs: "Telephone URL opened by the OS." },
	{ Scheme: "callto", Symbol: "Callto", Family: "External", Match: "Exact", Authority: "Forbidden", Path: "Any", Owner: "OS/PlatformOpener", Capabilities: ["ExternalOpen"], Origins: ["extHost", "wind", "mountain", "test", "native"], Navigation: "CustomRegistered", Reserved: false, Docs: "Callto URL opened by the OS." },
	{ Scheme: "sms", Symbol: "Sms", Family: "External", Match: "Exact", Authority: "Forbidden", Path: "Any", Owner: "OS/PlatformOpener", Capabilities: ["ExternalOpen"], Origins: ["extHost", "wind", "mountain", "test", "native"], Navigation: "CustomRegistered", Reserved: false, Docs: "SMS URL opened by the OS." },
	{ Scheme: "ssh", Symbol: "SSH", Family: "External", Match: "Exact", Authority: "Optional", Path: "Any", Owner: "OS/PlatformOpener", Capabilities: ["ExternalOpen"], Origins: ["extHost", "wind", "mountain", "test", "native"], Navigation: "CustomRegistered", Reserved: false, Docs: "SSH URL opened by the OS." },
	{ Scheme: "slack", Symbol: "Slack", Family: "External", Match: "Exact", Authority: "Optional", Path: "Any", Owner: "OS/PlatformOpener", Capabilities: ["ExternalOpen"], Origins: ["extHost", "wind", "mountain", "test", "native"], Navigation: "CustomRegistered", Reserved: false, Docs: "Slack URL opened by the OS." },
	{ Scheme: "teams", Symbol: "Teams", Family: "External", Match: "Exact", Authority: "Optional", Path: "Any", Owner: "OS/PlatformOpener", Capabilities: ["ExternalOpen"], Origins: ["extHost", "wind", "mountain", "test", "native"], Navigation: "CustomRegistered", Reserved: false, Docs: "Teams URL opened by the OS." },
	{ Scheme: "zoommtg", Symbol: "Zoommtg", Family: "External", Match: "Exact", Authority: "Optional", Path: "Any", Owner: "OS/PlatformOpener", Capabilities: ["ExternalOpen"], Origins: ["extHost", "wind", "mountain", "test", "native"], Navigation: "CustomRegistered", Reserved: false, Docs: "Zoom meeting URL opened by the OS." },
	{ Scheme: "x-github-client", Symbol: "XGitHubClient", Family: "External", Match: "Exact", Authority: "Optional", Path: "Any", Owner: "OS/PlatformOpener", Capabilities: ["ExternalOpen"], Origins: ["extHost", "wind", "mountain", "test", "native"], Navigation: "CustomRegistered", Reserved: false, Docs: "GitHub Desktop client URL opened by the OS." },
	{ Scheme: "github-windows", Symbol: "GitHubWindows", Family: "External", Match: "Exact", Authority: "Optional", Path: "Any", Owner: "OS/PlatformOpener", Capabilities: ["ExternalOpen"], Origins: ["extHost", "wind", "mountain", "test", "native"], Navigation: "CustomRegistered", Reserved: false, Docs: "GitHub Windows client URL opened by the OS." },
	{ Scheme: "vsls", Symbol: "Vsls", Family: "External", Match: "Exact", Authority: "Optional", Path: "Any", Owner: "OS/PlatformOpener", Capabilities: ["ExternalOpen"], Origins: ["extHost", "wind", "mountain", "test", "native"], Navigation: "CustomRegistered", Reserved: false, Docs: "VS Live Share URL opened by the OS." },
	{ Scheme: "git", Symbol: "Git", Family: "Custom", Match: "Exact", Authority: "Forbidden", Path: "Any", Owner: "Git extension/Cocoon FileSystemProvider", Capabilities: ["Read", "Document", "ExtensionOwned"], Origins: ["extHost", "wind", "mountain", "test", "native"], Navigation: "CustomRegistered", Reserved: false, Docs: "Git extension resource; no authority and any revision path." },
	{ Scheme: "inmemory", Symbol: "InMemory", Family: "Custom", Match: "Exact", Authority: "Optional", Path: "Any", Owner: "Cocoon/ExtensionHost", Capabilities: ["Read", "Document", "ExtensionOwned"], Origins: ["extHost", "wind", "mountain", "test", "native"], Navigation: "CustomRegistered", Reserved: false, Docs: "In-memory extension-host resource; optional authority and any path." },
	{ Scheme: "vscode-*", Symbol: "VSCodeFamily", Family: "VSCode", Match: "Prefix", Authority: "Optional", Path: "Any", Owner: "Mountain/VS Code workbench", Capabilities: ["Document"], Origins: ["extHost", "wind", "mountain", "test", "native"], Navigation: "CustomRegistered", Reserved: false, Docs: "Any other vscode-* workbench resource; optional authority and any path." },
	{ Scheme: "*", Symbol: "Custom", Family: "Custom", Match: "Fallback", Authority: "Optional", Path: "Any", Owner: "Extension/FileSystemProvider (Cocoon/Mountain registry)", Capabilities: ["Read", "Write", "Document", "ExtensionOwned"], Origins: ["extHost", "wind", "mountain", "test", "native"], Navigation: "CustomRegistered", Reserved: false, Docs: "Any other syntactically valid scheme is served by the extension provider registry or the OS opener." },
];

const FindExact = (Scheme: string): URISchemeRow | undefined =>
	URISchemes.find(
		(Each) => Each.Match === "Exact" && Each.Scheme === Scheme,
	);

const FindPrefix = (Scheme: string): URISchemeRow | undefined =>
	URISchemes.find(
		(Each) =>
			Each.Match === "Prefix" &&
			Each.Scheme.endsWith("*") &&
			Scheme.startsWith(Each.Scheme.slice(0, -1)),
	);

const FindFallback = (): URISchemeRow =>
	URISchemes.find((Each) => Each.Match === "Fallback") as URISchemeRow;

export const FindURISchemeRow = (Scheme: string): URISchemeRow => {
	const Lower = Scheme.toLowerCase();

	return FindExact(Lower) ?? FindPrefix(Lower) ?? FindFallback();
};

export const IsURISchemeSyntax = (Scheme: string): boolean =>
	/^[A-Za-z][A-Za-z0-9+.-]*$/.test(Scheme);

export const IsWebviewReservedScheme = (Scheme: string): boolean =>
	FindExact(Scheme.toLowerCase())?.Reserved === true;

export const IsExternalOpenScheme = (Scheme: string): boolean =>
	FindExact(Scheme.toLowerCase())?.Capabilities.includes("ExternalOpen") ===
	true;

export const URISchemeOriginAllows = (
	Scheme: string,
	Origin: URISchemeOrigin,
): boolean => FindURISchemeRow(Scheme).Origins.includes(Origin);

export const URISchemeNavigationAllows = (
	Scheme: string,
	Host: string | undefined,
	CustomProtocols: readonly string[],
): boolean => {
	const Normalized = Scheme.toLowerCase();

	const Row = FindURISchemeRow(Normalized);

	if (Row.Navigation === "Allow") return true;

	if (Row.Navigation === "LoopbackOnly") {
		return Host === "localhost" || Host === "127.0.0.1" || Host === "::1";
	}

	return CustomProtocols.includes(Normalized);
};

export const ValidateURISchemeAuthorityPath = (
	Scheme: string,
	Authority: string,
	Path: string,
): boolean => {
	const Row = FindURISchemeRow(Scheme);

	if (Row.Authority === "Required" && Authority.length === 0) return false;

	if (Row.Authority === "Forbidden" && Authority.length > 0) return false;

	if (Row.Path === "Absolute") {
		return Path.startsWith("/") || /^[A-Za-z]:[\\/]/.test(Path);
	}

	if (Row.Path === "Opaque") {
		return Path.length > 0 && !Path.startsWith("/");
	}

	return true;
};
