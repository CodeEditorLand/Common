//! # URISchemeRegistry: generated URI-scheme constants
//!
//! Projected from `Common::URI::Scheme::Table` by `Maintain Codegen URISchemeRegistry`;
//! consume through `Common::Generated::URISchemeRegistry`. Do not edit by hand.

/// `file` (File) owned by Mountain/FileSystem.
pub const File:&str = "file";

/// `untitled` (Untitled) owned by Mountain/DocumentProvider (Cocoon untitled model).
pub const Untitled:&str = "untitled";

/// `sky` (Sky) owned by Sky/Bridge.
pub const Sky:&str = "sky";

/// `cocoon` (Cocoon) owned by Cocoon/ReverseRPC.
pub const Cocoon:&str = "cocoon";

/// `vscode-remote` (VSCode) owned by Mountain/Workspace (remote authority).
pub const VSCodeRemote:&str = "vscode-remote";

/// `vscode-userdata` (VSCode) owned by Mountain/UserData.
pub const VSCodeUserData:&str = "vscode-userdata";

/// `vscode-settings` (VSCode) owned by Mountain/Settings.
pub const VSCodeSettings:&str = "vscode-settings";

/// `vscode-notebook-cell` (VSCode) owned by Mountain/NotebookProvider.
pub const VSCodeNotebookCell:&str = "vscode-notebook-cell";

/// `vscode-webview` (Webview) owned by Mountain/WebviewSchemeHandler.
pub const VSCodeWebview:&str = "vscode-webview";

/// `vscode-webview-resource` (Webview) owned by Mountain/WebviewSchemeHandler.
pub const VSCodeWebviewResource:&str = "vscode-webview-resource";

/// `vscode-resource` (Webview) owned by Mountain/WebviewSchemeHandler.
pub const VSCodeResource:&str = "vscode-resource";

/// `vscode-file` (Webview) owned by Mountain/VSCodeFileSchemeHandler.
pub const VSCodeFile:&str = "vscode-file";

/// `vscode` (Product) owned by OS/DeepLink + Mountain.
pub const VSCode:&str = "vscode";

/// `webview-panel` (Webview) owned by Mountain/WebviewProvider.
pub const WebviewPanel:&str = "webview-panel";

/// `fcd` (Product) owned by Mountain/LandSchemeHandler.
pub const Fcd:&str = "fcd";

/// `land` (Product) owned by OS/DeepLink + Mountain.
pub const Land:&str = "land";

/// `fiddee` (Product) owned by OS/DeepLink + Mountain.
pub const Fiddee:&str = "fiddee";

/// `tauri` (Webview) owned by Tauri/Webview.
pub const Tauri:&str = "tauri";

/// `asset` (Webview) owned by Tauri/Webview.
pub const Asset:&str = "asset";

/// `ipc` (Webview) owned by Tauri/Webview.
pub const IPC:&str = "ipc";

/// `data` (Webview) owned by Tauri/Webview.
pub const Data:&str = "data";

/// `blob` (Webview) owned by Tauri/Webview.
pub const Blob:&str = "blob";

/// `about` (Webview) owned by Tauri/Webview.
pub const About:&str = "about";

/// `http` (External) owned by OS/PlatformOpener.
pub const HTTP:&str = "http";

/// `https` (External) owned by OS/PlatformOpener.
pub const HTTPS:&str = "https";

/// `mailto` (External) owned by OS/PlatformOpener.
pub const Mailto:&str = "mailto";

/// `ftp` (External) owned by OS/PlatformOpener.
pub const FTP:&str = "ftp";

/// `ftps` (External) owned by OS/PlatformOpener.
pub const FTPS:&str = "ftps";

/// `tel` (External) owned by OS/PlatformOpener.
pub const Tel:&str = "tel";

/// `callto` (External) owned by OS/PlatformOpener.
pub const Callto:&str = "callto";

/// `sms` (External) owned by OS/PlatformOpener.
pub const Sms:&str = "sms";

/// `ssh` (External) owned by OS/PlatformOpener.
pub const SSH:&str = "ssh";

/// `slack` (External) owned by OS/PlatformOpener.
pub const Slack:&str = "slack";

/// `teams` (External) owned by OS/PlatformOpener.
pub const Teams:&str = "teams";

/// `zoommtg` (External) owned by OS/PlatformOpener.
pub const Zoommtg:&str = "zoommtg";

/// `x-github-client` (External) owned by OS/PlatformOpener.
pub const XGitHubClient:&str = "x-github-client";

/// `github-windows` (External) owned by OS/PlatformOpener.
pub const GitHubWindows:&str = "github-windows";

/// `vsls` (External) owned by OS/PlatformOpener.
pub const Vsls:&str = "vsls";

/// `git` (Custom) owned by Git extension/Cocoon FileSystemProvider.
pub const Git:&str = "git";

/// `inmemory` (Custom) owned by Cocoon/ExtensionHost.
pub const InMemory:&str = "inmemory";

/// `vscode-*` (VSCode) owned by Mountain/VS Code workbench.
pub const VSCodeFamily:&str = "vscode-*";

/// `*` (Custom) owned by Extension/FileSystemProvider (Cocoon/Mountain registry).
pub const Custom:&str = "*";

/// Number of URI-scheme rows.
pub const Count:usize = 42;
