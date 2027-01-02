//! # Route::Routes::Const: the 52 numbered route rows

/// The 52 numbered route rows: `R1`-`R50` plus the two `R24` variants.
pub const Const: [super::Descriptor::Struct; 52] = [
	super::Descriptor::Struct {
		ID: "R1",

		Shell: "Browser",

		Workbench: "Server",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Server"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Disabled,

		Status: "wired",

		Title: "Pure Node server (browser or headless)",

		Notes: "Pure Node server: Rest Flavor::Server; `serve.js --start-server` serves workbench + vanilla extension host; no Wind renderer.",
	},
	super::Descriptor::Struct {
		ID: "R2",

		Shell: "Tauri",

		Workbench: "Server",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Server"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Disabled,

		Status: "wired",

		Title: "Tauri webview + vanilla Node server",

		Notes: "Tauri shell + vanilla server: Mountain spawns SideCar Node `serve.js` and points the webview at the server URL; no Cocoon/Wind bridge.",
	},
	super::Descriptor::Struct {
		ID: "R3",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "wired",

		Title: "Tauri webview + static workbench + Cocoon node extension host",

		Notes: "Sidecar: Mountain serves the static tree and spawns Cocoon (vanilla extensionHostProcess.js); renderer uses TauriMainProcessService for the Sky workbench.",
	},
	super::Descriptor::Struct {
		ID: "R4",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "None",

		Transport: "TauriIPC",

		Compile: &["Static"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Disabled,

		Status: "renderer",

		Title: "Tauri webview + static workbench, no extension host",

		Notes: "Static workbench, no extension host: Mountain localhost static tree, no Cocoon spawn; Wind renderer `TauriChannelClient`.",
	},
	super::Descriptor::Struct {
		ID: "R5",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["IPC"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Tauri IPC route (own VS Code IPC inside Tauri)",

		Notes: "R5 IPC: Wind renderer `TauriChannelClient` (`MountainChannelFrame` binary framing) + Cocoon node ext host; Mountain R5 branch (`MountainChannelFrame` command/event, generated MainContext handlers) pending.",
	},
	super::Descriptor::Struct {
		ID: "R6",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "GroveWASM",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Disabled,

		Status: "declared",

		Title: "Tauri webview + Grove WASM extension host variant",

		Notes: "Grove WASM extension host launched by Mountain's Grove sidecar via the `ExtensionHostGrove` feature; Wind renderer `TauriChannelClient` for the vanilla workbench; policy Disabled because the Vine gRPC/Cocoon relay is not in this route (runtime launch probe pending).",
	},
	super::Descriptor::Struct {
		ID: "R7",

		Shell: "Electron",

		Workbench: "Desktop",

		ExtensionHost: "ServerNode",

		Transport: "ElectronIPC",

		Compile: &["Desktop"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "deprecated",

		Title: "Legacy Electron / Sky Electron workbench",

		Notes: "Legacy Electron/Sky Electron workbench (`debug-electron`); not a target; preserved as a mapping.",
	},
	super::Descriptor::Struct {
		ID: "R8",

		Shell: "Browser",

		Workbench: "Sky",

		ExtensionHost: "None",

		Transport: "None",

		Compile: &["Static"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "wired",

		Title: "Browser with Sky shell (Browser/BrowserProxy)",

		Notes: "Browser with Sky shell (Browser/BrowserProxy); browser polyfill IPC, no Tauri renderer.",
	},
	super::Descriptor::Struct {
		ID: "R9",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonInProcess",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Tauri + static workbench + Cocoon in-process",

		Notes: "Cocoon in-process (shim imports vanilla extension host in the same Node process); renderer `TauriChannelClient`.",
	},
	super::Descriptor::Struct {
		ID: "R10",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "WebWorker",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHostWorker"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Disabled,

		Status: "renderer",

		Title: "Tauri + browser workbench + WebWorker extension host",

		Notes: "WebWorker extension host (`extensionHostWorker.js`, web extensions only, no Node APIs); renderer `TauriChannelClient`.",
	},
	super::Descriptor::Struct {
		ID: "R11",

		Shell: "Tauri",

		Workbench: "Server",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Server"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Disabled,

		Status: "declared",

		Title: "Tauri + local server workbench proxied through Mountain",

		Notes: "Tauri + local server workbench proxied through Mountain (reverse proxy; still ServerWS/ServerNode).",
	},
	super::Descriptor::Struct {
		ID: "R12",

		Shell: "Tauri",

		Workbench: "RemoteWeb",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Static"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Remote,

		Status: "declared",

		Title: "Tauri + static workbench + remote vscode-server",

		Notes: "Tauri + static workbench + remote vscode-server over WebSocket/tunnel; vanilla workbench owns the ServerWS channel client; Wind renderer not in the path.",
	},
	super::Descriptor::Struct {
		ID: "R13",

		Shell: "Node",

		Workbench: "Sky",

		ExtensionHost: "CocoonNode",

		Transport: "WebSocketDirect",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Disabled,

		Status: "declared",

		Title: "Node server + Sky shell",

		Notes: "Node server + Sky shell served statically loading the workbench from the server URL (hybrid dev route).",
	},
	super::Descriptor::Struct {
		ID: "R14",

		Shell: "Tauri",

		Workbench: "Bundled",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["IPC"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Tauri + bundled workbench + Cocoon child + TauriIPC + IPC compile",

		Notes: "Tauri + bundled workbench + Cocoon child + TauriChannel + IPC compile (no HTTP server); Wind renderer `TauriChannelClient`.",
	},
	super::Descriptor::Struct {
		ID: "R15",

		Shell: "Browser",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "WebSocketDirect",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Disabled,

		Status: "legacy",

		Title: "Browser + standalone Cocoon over WebSocket (Mist)",

		Notes: "Browser + standalone Cocoon over WebSocket (Mist direct path); Wind transport `WebSocketDirect` is the `MistWebSocketTransport` tier, browser owns the renderer client.",
	},
	super::Descriptor::Struct {
		ID: "R16",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::Axes::Struct {
			Hosts: "Multi",

			Windows: "",

			Workspace: "",

			Offline: false,
		},

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Multi-host extension hosts",

		Notes: "Multi-host: N extension hosts share one main-thread peer; Mountain routes by host kind; Wind renderer `TauriChannelClient`.",
	},
	super::Descriptor::Struct {
		ID: "R17",

		Shell: "Tauri",

		Workbench: "Server",

		ExtensionHost: "ServerNode",

		Transport: "TauriIPC",

		Compile: &["Server"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Disabled,

		Status: "renderer",

		Title: "Server extension host + Tauri renderer transport",

		Notes: "Server extension host + Tauri renderer transport (hybrid): modeled as Static workbench + ServerNode ext host + TauriChannel; ServerWS invariant unchanged.",
	},
	super::Descriptor::Struct {
		ID: "R18",

		Shell: "Browser",

		Workbench: "Bundled",

		ExtensionHost: "GroveWASM",

		Transport: "WebSocketDirect",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Disabled,

		Status: "declared",

		Title: "Grove WASM browser workbench",

		Notes: "Grove WASM in the browser workbench (Grove sidecar; WASM extensions only; no Cocoon Node sidecar); browser polyfill renderer; matches the GroveWeb preset (Browser/Bundled/GroveWASM/WebSocketDirect); runtime launch probe pending.",
	},
	super::Descriptor::Struct {
		ID: "R19",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "None",

		Transport: "TauriIPC",

		Compile: &["Static"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Disabled,

		Status: "declared",

		Title: "Static workbench, no ext host, no server",

		Notes: "Static workbench, no extension host, no server (docs/preview/disabled mode); browser polyfill renderer.",
	},
	super::Descriptor::Struct {
		ID: "R20",

		Shell: "Tauri",

		Workbench: "RemoteWeb",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Static"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Remote,

		Status: "declared",

		Title: "Remote/tunnel",

		Notes: "Remote/tunnel: vanilla remote server + browser/Tauri shell; remote extension host; vanilla workbench owns ServerWS; Wind renderer not in the path.",
	},
	super::Descriptor::Struct {
		ID: "R21",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "WebWorker",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHostWorker"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Disabled,

		Status: "declared",

		Title: "Browser workbench + WebWorker extension host",

		Notes: "Browser workbench + WebWorker extension host (web extensions only); browser polyfill renderer.",
	},
	super::Descriptor::Struct {
		ID: "R22",

		Shell: "Tauri",

		Workbench: "Bundled",

		ExtensionHost: "WebWorker",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHostWorker"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Disabled,

		Status: "declared",

		Title: "Bundled browser workbench + WebWorker extension host",

		Notes: "Bundled workbench + WebWorker extension host; browser polyfill renderer.",
	},
	super::Descriptor::Struct {
		ID: "R23",

		Shell: "Browser",

		Workbench: "Bundled",

		ExtensionHost: "WebWorker",

		Transport: "WebSocketDirect",

		Compile: &["Static", "ExtensionHostWorker"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Disabled,

		Status: "renderer",

		Title: "Tauri + bundled workbench + WebWorker extension host",

		Notes: "Browser + bundled workbench + WebWorker extension host; Wind renderer `WebSocketDirect`.",
	},
	super::Descriptor::Struct {
		ID: "R24",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Bridge,

		Status: "renderer",

		Title: "NodeBridge vs Rust parent",

		Notes: "NodeBridge vs Rust parent for the Cocoon hop: NodeBridge = Cocoon Node shim forwarding MainContext to Mountain; Rust parent pending. Wind renderer `TauriChannelClient`.",
	},
	super::Descriptor::Struct {
		ID: "R24-NodeBridge",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Bridge,

		Status: "renderer",

		Title: "R24 NodeBridge hop",

		Notes: "R24 NodeBridge variant: Cocoon Node shim forwarding MainContext to Mountain.",
	},
	super::Descriptor::Struct {
		ID: "R24-RustParent",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "R24 Rust parent",

		Notes: "R24 Rust-parent variant: Cocoon child parented by the Rust host over loopback.",
	},
	super::Descriptor::Struct {
		ID: "R25",

		Shell: "Tauri",

		Workbench: "Sky",

		ExtensionHost: "CocoonNode",

		Transport: "TauriEvents",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "legacy",

		Title: "TauriEvents legacy bridge",

		Notes: "TauriEvents legacy `sky://` event bridge only (legacy Sky workbench); retired for vanilla workbench routes.",
	},
	super::Descriptor::Struct {
		ID: "R26",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "TauriChannel",

		Compile: &["IPC"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "wired",

		Title: "TauriChannel",

		Notes: "TauriChannel renderer: Wind `TauriMainProcessService` (Sky) or `TauriChannelClient` (vanilla workbench) over Tauri IPC.",
	},
	super::Descriptor::Struct {
		ID: "R27",

		Shell: "Tauri",

		Workbench: "Server",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Server"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Disabled,

		Status: "declared",

		Title: "Server proxied through Mountain",

		Notes: "Server proxied through Mountain (still ServerWS/ServerNode); vanilla workbench owns the channel client.",
	},
	super::Descriptor::Struct {
		ID: "R28",

		Shell: "Tauri",

		Workbench: "Server",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Server"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Remote,

		Status: "declared",

		Title: "Remote extension host",

		Notes: "Remote extension host over WebSocket/tunnel; vanilla workbench owns ServerWS; Wind renderer not in the path.",
	},
	super::Descriptor::Struct {
		ID: "R29",

		Shell: "Tauri",

		Workbench: "Server",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Server"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Disabled,

		Status: "wired",

		Title: "Server + external browser",

		Notes: "Server + external browser (pure Node server, browser tab); no Wind renderer.",
	},
	super::Descriptor::Struct {
		ID: "R30",

		Shell: "Tauri",

		Workbench: "Embedded",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Embedded",

		Notes: "Embedded workbench: Mountain embeds the bundled workbench assets (Tauri asset/embed protocol) and the webview loads them; Wind renderer `TauriChannelClient`; `vscode-file://` reads route through Mountain `Channel.FileRead` (Rest `Rewrite/Polyfill/FileProtocol.ts`).",
	},
	super::Descriptor::Struct {
		ID: "R31",

		Shell: "Tauri",

		Workbench: "Embedded",

		ExtensionHost: "None",

		Transport: "TauriIPC",

		Compile: &["Static"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Minimal embedded",

		Notes: "Minimal embedded: embedded bundled workbench with no extension host; Wind renderer `TauriChannelClient`.",
	},
	super::Descriptor::Struct {
		ID: "R32",

		Shell: "Tauri",

		Workbench: "Bundled",

		ExtensionHost: "CocoonInProcess",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Cocoon in-process",

		Notes: "Cocoon in-process (no child isolation); Wind renderer `TauriChannelClient`.",
	},
	super::Descriptor::Struct {
		ID: "R33",

		Shell: "Node",

		Workbench: "None",

		ExtensionHost: "CocoonNode",

		Transport: "WebSocketDirect",

		Compile: &["ExtensionHost"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "declared",

		Title: "Headless extension host",

		Notes: "Headless extension host: Shell Node, vanilla server, no window/renderer; Wind renderer plan `Headless: true`, `MainProcessService: None`.",
	},
	super::Descriptor::Struct {
		ID: "R34",

		Shell: "Node",

		Workbench: "None",

		ExtensionHost: "WebWorker",

		Transport: "WebSocketDirect",

		Compile: &["Static", "ExtensionHostWorker"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Disabled,

		Status: "declared",

		Title: "Headless worker extension host",

		Notes: "Headless WebWorker extension host: Shell Node, Workbench None, Transport WebSocketDirect, Compile Static,ExtensionHostWorker; matches the HeadlessWorker preset.",
	},
	super::Descriptor::Struct {
		ID: "R35",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::Axes::Struct {
			Hosts: "",

			Windows: "Multi",

			Workspace: "",

			Offline: false,
		},

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Multi-window",

		Notes: "Multi-window: Mountain opens N webview windows over one main-thread peer; Wind renderer `TauriChannelClient` per window.",
	},
	super::Descriptor::Struct {
		ID: "R36",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::Axes::Struct {
			Hosts: "",

			Windows: "",

			Workspace: "Multi",

			Offline: false,
		},

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Multi-workspace",

		Notes: "Multi-workspace: several workspaces in one window; Mountain routes workspace channels; Wind renderer `TauriChannelClient`.",
	},
	super::Descriptor::Struct {
		ID: "R37",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "WebWorker",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHostWorker"],

		Axes: super::Axes::Struct {
			Hosts: "Multi",

			Windows: "",

			Workspace: "",

			Offline: false,
		},

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Multi-host",

		Notes: "Multi-host: per-workspace/extension/worker/remote hosts; Mountain routes by host kind; Wind renderer `TauriChannelClient`.",
	},
	super::Descriptor::Struct {
		ID: "R38",

		Shell: "Tauri",

		Workbench: "RemoteWeb",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Static"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Remote,

		Status: "declared",

		Title: "Remote tunnel",

		Notes: "Remote tunnel: vanilla remote server/tunnel over WebSocket; vanilla workbench owns ServerWS; Wind renderer not in the path.",
	},
	super::Descriptor::Struct {
		ID: "R39",

		Shell: "Tauri",

		Workbench: "Embedded",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Portable single-file",

		Notes: "Portable single-file: bundled workbench in a single-file shell; Wind renderer `TauriChannelClient`.",
	},
	super::Descriptor::Struct {
		ID: "R40",

		Shell: "Browser",

		Workbench: "Bundled",

		ExtensionHost: "WebWorker",

		Transport: "None",

		Compile: &["Static", "ExtensionHostWorker"],

		Axes: super::Axes::Struct { Hosts: "", Windows: "", Workspace: "", Offline: true },

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "declared",

		Title: "Offline/PWA",

		Notes: "Offline/PWA: browser shell with bundled workbench and offline cache (service worker cache named by Wind's `__INCREMENT__` build id from Defines.ts); no Tauri renderer.",
	},
	super::Descriptor::Struct {
		ID: "R41",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "declared",

		Title: "Dev hot reload",

		Notes: "Dev hot reload: browser Sky shell against the dev server; browser polyfill renderer.",
	},
	super::Descriptor::Struct {
		ID: "R42",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Test/smoke",

		Notes: "Test/smoke: bundled workbench in the Tauri shell; Wind renderer `TauriChannelClient`.",
	},
	super::Descriptor::Struct {
		ID: "R43",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "None",

		Transport: "TauriIPC",

		Compile: &["Static"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Disabled,

		Status: "renderer",

		Title: "Minimal shell",

		Notes: "Minimal shell: bundled workbench with no extension host; Wind renderer `TauriChannelClient`.",
	},
	super::Descriptor::Struct {
		ID: "R44",

		Shell: "Tauri",

		Workbench: "Bundled",

		ExtensionHost: "CocoonNode",

		Transport: "TauriChannel",

		Compile: &["IPC"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Tauri bundled workbench + Cocoon child + TauriChannel (IPC preset)",

		Notes: "Exact-dimension route for the IPC preset (Tauri/Bundled/CocoonNode/TauriChannel/Compile IPC); Wind renderer `TauriChannelClient` over the `MountainChannelFrame` IPC framing.",
	},
	super::Descriptor::Struct {
		ID: "R45",

		Shell: "Tauri",

		Workbench: "Sky",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Tauri + Sky shell + Cocoon node extension host over TauriIPC",

		Notes: "Exact-dimension route for the Sky preset (Tauri/Sky/CocoonNode/TauriIPC); the legacy `R25` TauriEvents bridge stays retired for vanilla workbench routes.",
	},
	super::Descriptor::Struct {
		ID: "R46",

		Shell: "Tauri",

		Workbench: "Sky",

		ExtensionHost: "CocoonNode",

		Transport: "VinegRPCWeb",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "declared",

		Title: "Tauri + Sky shell + VinegRPCWeb renderer",

		Notes: "Exact-dimension route for the SkyVinegRPCWeb preset (Tauri/Sky/CocoonNode/VinegRPCWeb); Vine gRPC-Web host boundary over the Sky renderer.",
	},
	super::Descriptor::Struct {
		ID: "R47",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "VinegRPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "declared",

		Title: "Tauri static workbench + Vine gRPC renderer",

		Notes: "Exact-dimension route for the VinegRPC preset (Tauri/Static/CocoonNode/VinegRPC); Vine gRPC host boundary, not the TauriIPC Sidecar route.",
	},
	super::Descriptor::Struct {
		ID: "R48",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "VinegRPCWeb",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "declared",

		Title: "Tauri static workbench + Vine gRPC-Web renderer",

		Notes: "Exact-dimension route for the VinegRPCWeb preset (Tauri/Static/CocoonNode/VinegRPCWeb); Vine gRPC-Web host boundary.",
	},
	super::Descriptor::Struct {
		ID: "R49",

		Shell: "Tauri",

		Workbench: "Bundled",

		ExtensionHost: "CocoonNode",

		Transport: "VinegRPCWeb",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Loopback,

		Status: "declared",

		Title: "Tauri bundled workbench + Vine gRPC-Web renderer",

		Notes: "Exact-dimension route for the BundledVinegRPCWeb preset (Tauri/Bundled/CocoonNode/VinegRPCWeb).",
	},
	super::Descriptor::Struct {
		ID: "R50",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "WebWorker",

		Transport: "VinegRPCWeb",

		Compile: &["Static", "ExtensionHostWorker"],

		Axes: super::Axes::Struct::None,

		Policy: super::PolicyKind::Enum::Disabled,

		Status: "declared",

		Title: "Tauri static workbench + WebWorker extension host + Vine gRPC-Web renderer",

		Notes: "Exact-dimension route for the WorkerVinegRPCWeb preset (Tauri/Static/WebWorker/VinegRPCWeb); policy Disabled with the worker VinegRPCWeb preset.",
	},
];
