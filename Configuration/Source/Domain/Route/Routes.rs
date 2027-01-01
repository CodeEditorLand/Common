//! # Route::Routes: the one authored numbered-route, variant, named-route and preset table
//!
//! ## Contract
//!
//! - `Const: [Descriptor; 52]`: the 50 numbered routes `R1`-`R50` plus the two
//!   `R24` variants (`R24-NodeBridge`, `R24-RustParent`), each with its five
//!   dimensions (`Shell`, `Workbench`, `ExtensionHost`, `Transport`,
//!   `Compile`), typed `Axes`, closed `Policy`, lifecycle `Status`, `Title` and
//!   `Notes`; `R44`-`R50` are the exact-dimension routes for the `IPC`, `Sky`,
//!   `SkyVinegRPCWeb`, `VinegRPC`, `VinegRPCWeb`, `BundledVinegRPCWeb` and
//!   `WorkerVinegRPCWeb` presets.
//! - `Named_Rows: [Named; 35]`: the 23 route presets (dimensions in
//!   `Presets::Const`) and 12 route aliases (`Base` names the canonical
//!   numbered route), each with its closed `Policy`.
//! - `Extra_Presets: [ExtraPreset; 2]`: the two Wind presets `Legacy` and
//!   `Offline` (with `Offline.Axes.Offline = true`) that `Presets::Const`
//!   omits; `All_Presets()` returns the 25 presets in name order and
//!   `Preset_Shape` resolves one.
//! - `Find`, `Find_Named`, `Policy_Of`, `Shape_Of`, `Rows`, `All_Presets` and
//!   `Validate` are the one accessor surface; `Rows()` returns the 87 `(Name,
//!   Policy)` rows in canonical order.
//! - `MUST` keep this file the single authored owner of the numbered-route
//!   shapes/policies/axes, named-route policies and extra presets: Vine
//!   `Route::Table::Routes`, Cocoon `RoutePolicies`, Wind
//!   `RouteCatalog`/`RoutePresets`, Water `RouteRecord::Named_Rows` and
//!   Maintain's route fallbacks derive from or re-export it instead of
//!   maintaining parallel literals.
//!
//! ## Limits
//!
//! - Data and pure accessors only: route resolution, validation and security
//!   enforcement stay in Mountain, Vine, Cocoon and Wind.

// Closed route policy label family.
Carrier::Define_Closed_Module!(
	PolicyKind,
	Default = Disabled,
	Disabled,
	Loopback,
	Bridge,
	Remote
);

/// Typed route axes beyond the five dimensions (multi-host/window/workspace and
/// offline).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Axes {
	/// Host multiplicity label (`""` or `"Multi"`).
	pub Hosts: &'static str,

	/// Window multiplicity label (`""` or `"Multi"`).
	pub Windows: &'static str,

	/// Workspace multiplicity label (`""` or `"Multi"`).
	pub Workspace: &'static str,

	/// Whether the route runs offline.
	pub Offline: bool,
}

impl Axes {
	/// Empty axes.
	pub const None: Axes =
		Axes { Hosts: "", Windows: "", Workspace: "", Offline: false };

	/// Whether every axis is at its default.
	pub const fn Is_None(self) -> bool {
		self.Hosts.is_empty()
			&& self.Windows.is_empty()
			&& self.Workspace.is_empty()
			&& !self.Offline
	}
}

/// One numbered route row: dimensions, typed axes, closed policy, lifecycle
/// status, title and notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Descriptor {
	/// Route identity (`R1`-`R43` or one `R24` variant).
	pub ID: &'static str,

	/// Shell dimension (`Tauri`, `Browser`, `Node`, `Electron`).
	pub Shell: &'static str,

	/// Workbench dimension (`Server`, `Static`, `Bundled`, `Sky`, `Embedded`,
	/// `RemoteWeb`, `Desktop`, `None`).
	pub Workbench: &'static str,

	/// Extension-host dimension (`ServerNode`, `CocoonNode`,
	/// `CocoonInProcess`, `GroveWASM`, `WebWorker`, `None`).
	pub ExtensionHost: &'static str,

	/// Transport dimension (`ServerWS`, `TauriIPC`, `TauriChannel`,
	/// `TauriEvents`, `WebSocketDirect`, `VinegRPC`, `VinegRPCWeb`,
	/// `ElectronIPC`, `None`).
	pub Transport: &'static str,

	/// Rest/Sky compile flavours for the route.
	pub Compile: &'static [&'static str],

	/// Typed route axes.
	pub Axes: Axes,

	/// Closed route policy.
	pub Policy: PolicyKind::Enum,

	/// Lifecycle status (`wired`, `renderer`, `declared`, `legacy`,
	/// `deprecated`).
	pub Status: &'static str,

	/// One-line route title.
	pub Title: &'static str,

	/// Route notes and rationale.
	pub Notes: &'static str,
}

/// One named route row: a route preset name or a route alias with its closed
/// policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Named {
	/// Preset or alias name.
	pub Name: &'static str,

	/// Closed route policy.
	pub Policy: PolicyKind::Enum,

	/// Canonical numbered route the alias maps to; empty for a preset whose
	/// dimensions live in `Presets::Const`.
	pub Base: &'static str,
}

/// One preset row beyond `Presets::Const`: name, dimensions and axes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExtraPreset {
	/// Preset name.
	pub Name: &'static str,

	/// Shell dimension.
	pub Shell: &'static str,

	/// Workbench dimension.
	pub Workbench: &'static str,

	/// Extension-host dimension.
	pub ExtensionHost: &'static str,

	/// Transport dimension.
	pub Transport: &'static str,

	/// Rest/Sky compile flavours.
	pub Compile: &'static [&'static str],

	/// Typed route axes.
	pub Axes: Axes,
}

/// The 52 numbered route rows: `R1`-`R50` plus the two `R24` variants.
pub const Const: [Descriptor; 52] = [
	Descriptor {
		ID: "R1",

		Shell: "Browser",

		Workbench: "Server",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Server"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Status: "wired",

		Title: "Pure Node server (browser or headless)",

		Notes: "Pure Node server: Rest Flavor::Server; `serve.js --start-server` serves workbench + vanilla extension host; no Wind renderer.",
	},
	Descriptor {
		ID: "R2",

		Shell: "Tauri",

		Workbench: "Server",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Server"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Status: "wired",

		Title: "Tauri webview + vanilla Node server",

		Notes: "Tauri shell + vanilla server: Mountain spawns SideCar Node `serve.js` and points the webview at the server URL; no Cocoon/Wind bridge.",
	},
	Descriptor {
		ID: "R3",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Status: "wired",

		Title: "Tauri webview + static workbench + Cocoon node extension host",

		Notes: "Sidecar: Mountain serves the static tree and spawns Cocoon (vanilla extensionHostProcess.js); renderer uses TauriMainProcessService for the Sky workbench.",
	},
	Descriptor {
		ID: "R4",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "None",

		Transport: "TauriIPC",

		Compile: &["Static"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Status: "renderer",

		Title: "Tauri webview + static workbench, no extension host",

		Notes: "Static workbench, no extension host: Mountain localhost static tree, no Cocoon spawn; Wind renderer `TauriChannelClient`.",
	},
	Descriptor {
		ID: "R5",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["IPC"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Tauri IPC route (own VS Code IPC inside Tauri)",

		Notes: "R5 IPC: Wind renderer `TauriChannelClient` (`MountainChannelFrame` binary framing) + Cocoon node ext host; Mountain R5 branch (`MountainChannelFrame` command/event, generated MainContext handlers) pending.",
	},
	Descriptor {
		ID: "R6",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "GroveWASM",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Status: "declared",

		Title: "Tauri webview + Grove WASM extension host variant",

		Notes: "Grove WASM extension host launched by Mountain's Grove sidecar via the `ExtensionHostGrove` feature; Wind renderer `TauriChannelClient` for the vanilla workbench; policy Disabled because the Vine gRPC/Cocoon relay is not in this route (runtime launch probe pending).",
	},
	Descriptor {
		ID: "R7",

		Shell: "Electron",

		Workbench: "Desktop",

		ExtensionHost: "ServerNode",

		Transport: "ElectronIPC",

		Compile: &["Desktop"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Status: "deprecated",

		Title: "Legacy Electron / Sky Electron workbench",

		Notes: "Legacy Electron/Sky Electron workbench (`debug-electron`); not a target; preserved as a mapping.",
	},
	Descriptor {
		ID: "R8",

		Shell: "Browser",

		Workbench: "Sky",

		ExtensionHost: "None",

		Transport: "None",

		Compile: &["Static"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Status: "wired",

		Title: "Browser with Sky shell (Browser/BrowserProxy)",

		Notes: "Browser with Sky shell (Browser/BrowserProxy); browser polyfill IPC, no Tauri renderer.",
	},
	Descriptor {
		ID: "R9",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonInProcess",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Tauri + static workbench + Cocoon in-process",

		Notes: "Cocoon in-process (shim imports vanilla extension host in the same Node process); renderer `TauriChannelClient`.",
	},
	Descriptor {
		ID: "R10",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "WebWorker",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHostWorker"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Status: "renderer",

		Title: "Tauri + browser workbench + WebWorker extension host",

		Notes: "WebWorker extension host (`extensionHostWorker.js`, web extensions only, no Node APIs); renderer `TauriChannelClient`.",
	},
	Descriptor {
		ID: "R11",

		Shell: "Tauri",

		Workbench: "Server",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Server"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Status: "declared",

		Title: "Tauri + local server workbench proxied through Mountain",

		Notes: "Tauri + local server workbench proxied through Mountain (reverse proxy; still ServerWS/ServerNode).",
	},
	Descriptor {
		ID: "R12",

		Shell: "Tauri",

		Workbench: "RemoteWeb",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Static"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Remote,

		Status: "declared",

		Title: "Tauri + static workbench + remote vscode-server",

		Notes: "Tauri + static workbench + remote vscode-server over WebSocket/tunnel; vanilla workbench owns the ServerWS channel client; Wind renderer not in the path.",
	},
	Descriptor {
		ID: "R13",

		Shell: "Node",

		Workbench: "Sky",

		ExtensionHost: "CocoonNode",

		Transport: "WebSocketDirect",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Status: "declared",

		Title: "Node server + Sky shell",

		Notes: "Node server + Sky shell served statically loading the workbench from the server URL (hybrid dev route).",
	},
	Descriptor {
		ID: "R14",

		Shell: "Tauri",

		Workbench: "Bundled",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["IPC"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Tauri + bundled workbench + Cocoon child + TauriIPC + IPC compile",

		Notes: "Tauri + bundled workbench + Cocoon child + TauriChannel + IPC compile (no HTTP server); Wind renderer `TauriChannelClient`.",
	},
	Descriptor {
		ID: "R15",

		Shell: "Browser",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "WebSocketDirect",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Status: "legacy",

		Title: "Browser + standalone Cocoon over WebSocket (Mist)",

		Notes: "Browser + standalone Cocoon over WebSocket (Mist direct path); Wind transport `WebSocketDirect` is the `MistWebSocketTransport` tier, browser owns the renderer client.",
	},
	Descriptor {
		ID: "R16",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes {
			Hosts: "Multi",

			Windows: "",

			Workspace: "",

			Offline: false,
		},

		Policy: PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Multi-host extension hosts",

		Notes: "Multi-host: N extension hosts share one main-thread peer; Mountain routes by host kind; Wind renderer `TauriChannelClient`.",
	},
	Descriptor {
		ID: "R17",

		Shell: "Tauri",

		Workbench: "Server",

		ExtensionHost: "ServerNode",

		Transport: "TauriIPC",

		Compile: &["Server"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Status: "renderer",

		Title: "Server extension host + Tauri renderer transport",

		Notes: "Server extension host + Tauri renderer transport (hybrid): modeled as Static workbench + ServerNode ext host + TauriChannel; ServerWS invariant unchanged.",
	},
	Descriptor {
		ID: "R18",

		Shell: "Browser",

		Workbench: "Bundled",

		ExtensionHost: "GroveWASM",

		Transport: "WebSocketDirect",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Status: "declared",

		Title: "Grove WASM browser workbench",

		Notes: "Grove WASM in the browser workbench (Grove sidecar; WASM extensions only; no Cocoon Node sidecar); browser polyfill renderer; matches the GroveWeb preset (Browser/Bundled/GroveWASM/WebSocketDirect); runtime launch probe pending.",
	},
	Descriptor {
		ID: "R19",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "None",

		Transport: "TauriIPC",

		Compile: &["Static"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Status: "declared",

		Title: "Static workbench, no ext host, no server",

		Notes: "Static workbench, no extension host, no server (docs/preview/disabled mode); browser polyfill renderer.",
	},
	Descriptor {
		ID: "R20",

		Shell: "Tauri",

		Workbench: "RemoteWeb",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Static"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Remote,

		Status: "declared",

		Title: "Remote/tunnel",

		Notes: "Remote/tunnel: vanilla remote server + browser/Tauri shell; remote extension host; vanilla workbench owns ServerWS; Wind renderer not in the path.",
	},
	Descriptor {
		ID: "R21",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "WebWorker",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHostWorker"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Status: "declared",

		Title: "Browser workbench + WebWorker extension host",

		Notes: "Browser workbench + WebWorker extension host (web extensions only); browser polyfill renderer.",
	},
	Descriptor {
		ID: "R22",

		Shell: "Tauri",

		Workbench: "Bundled",

		ExtensionHost: "WebWorker",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHostWorker"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Status: "declared",

		Title: "Bundled browser workbench + WebWorker extension host",

		Notes: "Bundled workbench + WebWorker extension host; browser polyfill renderer.",
	},
	Descriptor {
		ID: "R23",

		Shell: "Browser",

		Workbench: "Bundled",

		ExtensionHost: "WebWorker",

		Transport: "WebSocketDirect",

		Compile: &["Static", "ExtensionHostWorker"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Status: "renderer",

		Title: "Tauri + bundled workbench + WebWorker extension host",

		Notes: "Browser + bundled workbench + WebWorker extension host; Wind renderer `WebSocketDirect`.",
	},
	Descriptor {
		ID: "R24",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Bridge,

		Status: "renderer",

		Title: "NodeBridge vs Rust parent",

		Notes: "NodeBridge vs Rust parent for the Cocoon hop: NodeBridge = Cocoon Node shim forwarding MainContext to Mountain; Rust parent pending. Wind renderer `TauriChannelClient`.",
	},
	Descriptor {
		ID: "R24-NodeBridge",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Bridge,

		Status: "renderer",

		Title: "R24 NodeBridge hop",

		Notes: "R24 NodeBridge variant: Cocoon Node shim forwarding MainContext to Mountain.",
	},
	Descriptor {
		ID: "R24-RustParent",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "R24 Rust parent",

		Notes: "R24 Rust-parent variant: Cocoon child parented by the Rust host over loopback.",
	},
	Descriptor {
		ID: "R25",

		Shell: "Tauri",

		Workbench: "Sky",

		ExtensionHost: "CocoonNode",

		Transport: "TauriEvents",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Status: "legacy",

		Title: "TauriEvents legacy bridge",

		Notes: "TauriEvents legacy `sky://` event bridge only (legacy Sky workbench); retired for vanilla workbench routes.",
	},
	Descriptor {
		ID: "R26",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "TauriChannel",

		Compile: &["IPC"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Status: "wired",

		Title: "TauriChannel",

		Notes: "TauriChannel renderer: Wind `TauriMainProcessService` (Sky) or `TauriChannelClient` (vanilla workbench) over Tauri IPC.",
	},
	Descriptor {
		ID: "R27",

		Shell: "Tauri",

		Workbench: "Server",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Server"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Status: "declared",

		Title: "Server proxied through Mountain",

		Notes: "Server proxied through Mountain (still ServerWS/ServerNode); vanilla workbench owns the channel client.",
	},
	Descriptor {
		ID: "R28",

		Shell: "Tauri",

		Workbench: "Server",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Server"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Remote,

		Status: "declared",

		Title: "Remote extension host",

		Notes: "Remote extension host over WebSocket/tunnel; vanilla workbench owns ServerWS; Wind renderer not in the path.",
	},
	Descriptor {
		ID: "R29",

		Shell: "Tauri",

		Workbench: "Server",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Server"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Status: "wired",

		Title: "Server + external browser",

		Notes: "Server + external browser (pure Node server, browser tab); no Wind renderer.",
	},
	Descriptor {
		ID: "R30",

		Shell: "Tauri",

		Workbench: "Embedded",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Embedded",

		Notes: "Embedded workbench: Mountain embeds the bundled workbench assets (Tauri asset/embed protocol) and the webview loads them; Wind renderer `TauriChannelClient`; `vscode-file://` reads route through Mountain `Channel.FileRead` (Rest `Rewrite/Polyfill/FileProtocol.ts`).",
	},
	Descriptor {
		ID: "R31",

		Shell: "Tauri",

		Workbench: "Embedded",

		ExtensionHost: "None",

		Transport: "TauriIPC",

		Compile: &["Static"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Minimal embedded",

		Notes: "Minimal embedded: embedded bundled workbench with no extension host; Wind renderer `TauriChannelClient`.",
	},
	Descriptor {
		ID: "R32",

		Shell: "Tauri",

		Workbench: "Bundled",

		ExtensionHost: "CocoonInProcess",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Cocoon in-process",

		Notes: "Cocoon in-process (no child isolation); Wind renderer `TauriChannelClient`.",
	},
	Descriptor {
		ID: "R33",

		Shell: "Node",

		Workbench: "None",

		ExtensionHost: "CocoonNode",

		Transport: "WebSocketDirect",

		Compile: &["ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Status: "declared",

		Title: "Headless extension host",

		Notes: "Headless extension host: Shell Node, vanilla server, no window/renderer; Wind renderer plan `Headless: true`, `MainProcessService: None`.",
	},
	Descriptor {
		ID: "R34",

		Shell: "Node",

		Workbench: "None",

		ExtensionHost: "WebWorker",

		Transport: "WebSocketDirect",

		Compile: &["Static", "ExtensionHostWorker"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Status: "declared",

		Title: "Headless worker extension host",

		Notes: "Headless WebWorker extension host: Shell Node, Workbench None, Transport WebSocketDirect, Compile Static,ExtensionHostWorker; matches the HeadlessWorker preset.",
	},
	Descriptor {
		ID: "R35",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes {
			Hosts: "",

			Windows: "Multi",

			Workspace: "",

			Offline: false,
		},

		Policy: PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Multi-window",

		Notes: "Multi-window: Mountain opens N webview windows over one main-thread peer; Wind renderer `TauriChannelClient` per window.",
	},
	Descriptor {
		ID: "R36",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes {
			Hosts: "",

			Windows: "",

			Workspace: "Multi",

			Offline: false,
		},

		Policy: PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Multi-workspace",

		Notes: "Multi-workspace: several workspaces in one window; Mountain routes workspace channels; Wind renderer `TauriChannelClient`.",
	},
	Descriptor {
		ID: "R37",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "WebWorker",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHostWorker"],

		Axes: Axes {
			Hosts: "Multi",

			Windows: "",

			Workspace: "",

			Offline: false,
		},

		Policy: PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Multi-host",

		Notes: "Multi-host: per-workspace/extension/worker/remote hosts; Mountain routes by host kind; Wind renderer `TauriChannelClient`.",
	},
	Descriptor {
		ID: "R38",

		Shell: "Tauri",

		Workbench: "RemoteWeb",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Static"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Remote,

		Status: "declared",

		Title: "Remote tunnel",

		Notes: "Remote tunnel: vanilla remote server/tunnel over WebSocket; vanilla workbench owns ServerWS; Wind renderer not in the path.",
	},
	Descriptor {
		ID: "R39",

		Shell: "Tauri",

		Workbench: "Embedded",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Portable single-file",

		Notes: "Portable single-file: bundled workbench in a single-file shell; Wind renderer `TauriChannelClient`.",
	},
	Descriptor {
		ID: "R40",

		Shell: "Browser",

		Workbench: "Bundled",

		ExtensionHost: "WebWorker",

		Transport: "None",

		Compile: &["Static", "ExtensionHostWorker"],

		Axes: Axes { Hosts: "", Windows: "", Workspace: "", Offline: true },

		Policy: PolicyKind::Enum::Loopback,

		Status: "declared",

		Title: "Offline/PWA",

		Notes: "Offline/PWA: browser shell with bundled workbench and offline cache (service worker cache named by Wind's `__INCREMENT__` build id from Defines.ts); no Tauri renderer.",
	},
	Descriptor {
		ID: "R41",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Status: "declared",

		Title: "Dev hot reload",

		Notes: "Dev hot reload: browser Sky shell against the dev server; browser polyfill renderer.",
	},
	Descriptor {
		ID: "R42",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Test/smoke",

		Notes: "Test/smoke: bundled workbench in the Tauri shell; Wind renderer `TauriChannelClient`.",
	},
	Descriptor {
		ID: "R43",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "None",

		Transport: "TauriIPC",

		Compile: &["Static"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Status: "renderer",

		Title: "Minimal shell",

		Notes: "Minimal shell: bundled workbench with no extension host; Wind renderer `TauriChannelClient`.",
	},
	Descriptor {
		ID: "R44",

		Shell: "Tauri",

		Workbench: "Bundled",

		ExtensionHost: "CocoonNode",

		Transport: "TauriChannel",

		Compile: &["IPC"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Tauri bundled workbench + Cocoon child + TauriChannel (IPC preset)",

		Notes: "Exact-dimension route for the IPC preset (Tauri/Bundled/CocoonNode/TauriChannel/Compile IPC); Wind renderer `TauriChannelClient` over the `MountainChannelFrame` IPC framing.",
	},
	Descriptor {
		ID: "R45",

		Shell: "Tauri",

		Workbench: "Sky",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Status: "renderer",

		Title: "Tauri + Sky shell + Cocoon node extension host over TauriIPC",

		Notes: "Exact-dimension route for the Sky preset (Tauri/Sky/CocoonNode/TauriIPC); the legacy `R25` TauriEvents bridge stays retired for vanilla workbench routes.",
	},
	Descriptor {
		ID: "R46",

		Shell: "Tauri",

		Workbench: "Sky",

		ExtensionHost: "CocoonNode",

		Transport: "VinegRPCWeb",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Status: "declared",

		Title: "Tauri + Sky shell + VinegRPCWeb renderer",

		Notes: "Exact-dimension route for the SkyVinegRPCWeb preset (Tauri/Sky/CocoonNode/VinegRPCWeb); Vine gRPC-Web host boundary over the Sky renderer.",
	},
	Descriptor {
		ID: "R47",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "VinegRPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Status: "declared",

		Title: "Tauri static workbench + Vine gRPC renderer",

		Notes: "Exact-dimension route for the VinegRPC preset (Tauri/Static/CocoonNode/VinegRPC); Vine gRPC host boundary, not the TauriIPC Sidecar route.",
	},
	Descriptor {
		ID: "R48",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "VinegRPCWeb",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Status: "declared",

		Title: "Tauri static workbench + Vine gRPC-Web renderer",

		Notes: "Exact-dimension route for the VinegRPCWeb preset (Tauri/Static/CocoonNode/VinegRPCWeb); Vine gRPC-Web host boundary.",
	},
	Descriptor {
		ID: "R49",

		Shell: "Tauri",

		Workbench: "Bundled",

		ExtensionHost: "CocoonNode",

		Transport: "VinegRPCWeb",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Loopback,

		Status: "declared",

		Title: "Tauri bundled workbench + Vine gRPC-Web renderer",

		Notes: "Exact-dimension route for the BundledVinegRPCWeb preset (Tauri/Bundled/CocoonNode/VinegRPCWeb).",
	},
	Descriptor {
		ID: "R50",

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "WebWorker",

		Transport: "VinegRPCWeb",

		Compile: &["Static", "ExtensionHostWorker"],

		Axes: Axes::None,

		Policy: PolicyKind::Enum::Disabled,

		Status: "declared",

		Title: "Tauri static workbench + WebWorker extension host + Vine gRPC-Web renderer",

		Notes: "Exact-dimension route for the WorkerVinegRPCWeb preset (Tauri/Static/WebWorker/VinegRPCWeb); policy Disabled with the worker VinegRPCWeb preset.",
	},
];

/// The 35 named route rows: 23 route presets plus 12 route aliases.
pub const Named_Rows: [Named; 35] = [
	Named { Name: "Server", Policy: PolicyKind::Enum::Disabled, Base: "" },
	Named {
		Name: "ServerBrowser",

		Policy: PolicyKind::Enum::Disabled,

		Base: "",
	},
	Named { Name: "ServerNode", Policy: PolicyKind::Enum::Disabled, Base: "" },
	Named { Name: "Static", Policy: PolicyKind::Enum::Disabled, Base: "" },
	Named { Name: "Sidecar", Policy: PolicyKind::Enum::Loopback, Base: "" },
	Named { Name: "Sky", Policy: PolicyKind::Enum::Loopback, Base: "" },
	Named { Name: "Bundled", Policy: PolicyKind::Enum::Loopback, Base: "" },
	Named { Name: "Embedded", Policy: PolicyKind::Enum::Loopback, Base: "" },
	Named { Name: "Electron", Policy: PolicyKind::Enum::Loopback, Base: "" },
	Named { Name: "Grove", Policy: PolicyKind::Enum::Disabled, Base: "" },
	Named { Name: "GroveWeb", Policy: PolicyKind::Enum::Disabled, Base: "" },
	Named { Name: "IPC", Policy: PolicyKind::Enum::Loopback, Base: "" },
	Named { Name: "Minimal", Policy: PolicyKind::Enum::Loopback, Base: "" },
	Named { Name: "Worker", Policy: PolicyKind::Enum::Disabled, Base: "" },
	Named {
		Name: "WorkerBrowser",

		Policy: PolicyKind::Enum::Disabled,

		Base: "",
	},
	Named { Name: "VinegRPC", Policy: PolicyKind::Enum::Loopback, Base: "" },
	Named { Name: "VinegRPCWeb", Policy: PolicyKind::Enum::Loopback, Base: "" },
	Named {
		Name: "SkyVinegRPCWeb",

		Policy: PolicyKind::Enum::Loopback,

		Base: "",
	},
	Named {
		Name: "BundledVinegRPCWeb",

		Policy: PolicyKind::Enum::Loopback,

		Base: "",
	},
	Named {
		Name: "WorkerVinegRPCWeb",

		Policy: PolicyKind::Enum::Disabled,

		Base: "",
	},
	Named { Name: "Remote", Policy: PolicyKind::Enum::Remote, Base: "" },
	Named {
		Name: "NodeBridge",

		Policy: PolicyKind::Enum::Bridge,

		Base: "R24-NodeBridge",
	},
	Named {
		Name: "RustParent",

		Policy: PolicyKind::Enum::Loopback,

		Base: "R24-RustParent",
	},
	Named { Name: "Headless", Policy: PolicyKind::Enum::Loopback, Base: "" },
	Named {
		Name: "HeadlessWorker",

		Policy: PolicyKind::Enum::Disabled,

		Base: "",
	},
	Named {
		Name: "MultiWindow",

		Policy: PolicyKind::Enum::Loopback,

		Base: "R35",
	},
	Named {
		Name: "MultiWorkspace",

		Policy: PolicyKind::Enum::Loopback,

		Base: "R36",
	},
	Named {
		Name: "MultiHost",

		Policy: PolicyKind::Enum::Loopback,

		Base: "R37",
	},
	Named { Name: "Portable", Policy: PolicyKind::Enum::Loopback, Base: "R39" },
	Named { Name: "Offline", Policy: PolicyKind::Enum::Loopback, Base: "R40" },
	Named {
		Name: "HotReload",

		Policy: PolicyKind::Enum::Loopback,

		Base: "R41",
	},
	Named { Name: "Smoke", Policy: PolicyKind::Enum::Loopback, Base: "R42" },
	Named {
		Name: "WebWorker",

		Policy: PolicyKind::Enum::Disabled,

		Base: "R10",
	},
	Named { Name: "GroveWASM", Policy: PolicyKind::Enum::Disabled, Base: "R6" },
	Named {
		Name: "InProcess",

		Policy: PolicyKind::Enum::Loopback,

		Base: "R32",
	},
];

/// The two Wind presets `Presets::Const` omits: `Legacy` and `Offline`.
pub const Extra_Presets: [ExtraPreset; 2] = [
	ExtraPreset {
		Name: "Legacy",

		Shell: "Tauri",

		Workbench: "Sky",

		ExtensionHost: "CocoonNode",

		Transport: "TauriEvents",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes::None,
	},
	ExtraPreset {
		Name: "Offline",

		Shell: "Browser",

		Workbench: "Bundled",

		ExtensionHost: "CocoonNode",

		Transport: "None",

		Compile: &["Static", "ExtensionHost"],

		Axes: Axes { Hosts: "", Windows: "", Workspace: "", Offline: true },
	},
];

/// One resolved route shape row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shape {
	/// Shell dimension.
	pub Shell: &'static str,

	/// Workbench dimension.
	pub Workbench: &'static str,

	/// Extension-host dimension.
	pub ExtensionHost: &'static str,

	/// Transport dimension.
	pub Transport: &'static str,

	/// Rest/Sky compile flavours.
	pub Compile: Vec<&'static str>,

	/// Typed route axes.
	pub Axes: Axes,
}

/// One resolved preset row (name, dimensions and axes).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PresetRow {
	/// Preset name.
	pub Name: &'static str,

	/// Shell dimension.
	pub Shell: &'static str,

	/// Workbench dimension.
	pub Workbench: &'static str,

	/// Extension-host dimension.
	pub ExtensionHost: &'static str,

	/// Transport dimension.
	pub Transport: &'static str,

	/// Rest/Sky compile flavours.
	pub Compile: Vec<&'static str>,

	/// Typed route axes.
	pub Axes: Axes,
}

/// Finds one numbered route or `R24` variant row by identity.
pub fn Find(ID: &str) -> Option<&'static Descriptor> {
	Const.iter().find(|Each| Each.ID == ID)
}

/// Finds one named route row (preset or alias) by name.
pub fn Find_Named(Name: &str) -> Option<&'static Named> {
	Named_Rows.iter().find(|Each| Each.Name == Name)
}

/// Finds one extra preset row (`Legacy`, `Offline`) by name.
pub fn Find_Extra_Preset(Name: &str) -> Option<&'static ExtraPreset> {
	Extra_Presets.iter().find(|Each| Each.Name == Name)
}

/// Closed route policy for one numbered route, variant, preset or alias.
pub fn Policy_Of(Name: &str) -> Option<PolicyKind::Enum> {
	if let Some(Row) = Find(Name) {
		return Some(Row.Policy);
	}

	Find_Named(Name).map(|Row| Row.Policy)
}

/// Resolved preset dimensions and axes for one preset name (the 23
/// `Presets::Const` rows plus `Extra_Presets`).
pub fn Preset_Shape(Name: &str) -> Option<PresetRow> {
	if let Some(Preset) =
		super::Presets::Const.iter().find(|Each| Each.0 == Name)
	{
		return Some(PresetRow {
			Name: Preset.0,
			Shell: Preset.1,
			Workbench: Preset.2,
			ExtensionHost: Preset.3,
			Transport: Preset.4,
			Compile: Preset
				.5
				.split(',')
				.filter(|Each| !Each.is_empty())
				.collect(),
			Axes: Axes::None,
		});
	}

	if let Some(Extra) = Find_Extra_Preset(Name) {
		return Some(PresetRow {
			Name: Extra.Name,
			Shell: Extra.Shell,
			Workbench: Extra.Workbench,
			ExtensionHost: Extra.ExtensionHost,
			Transport: Extra.Transport,
			Compile: Extra.Compile.to_vec(),
			Axes: Extra.Axes,
		});
	}

	None
}

/// All 25 route presets (the 23 `Presets::Const` rows plus `Extra_Presets`) in
/// name order.
pub fn All_Presets() -> Vec<PresetRow> {
	let mut Rows: Vec<PresetRow> = super::Presets::Const
		.iter()
		.filter_map(|Each| Preset_Shape(Each.0))
		.collect();

	for Extra in Extra_Presets.iter() {
		if let Some(Row) = Preset_Shape(Extra.Name) {
			Rows.push(Row);
		}
	}

	Rows.sort_by(|Left, Right| Left.Name.cmp(Right.Name));

	Rows
}

/// Resolved dimensions for one numbered route, variant, preset or alias.
pub fn Shape_Of(Name: &str) -> Option<Shape> {
	if let Some(Row) = Find(Name) {
		return Some(Shape {
			Shell: Row.Shell,
			Workbench: Row.Workbench,
			ExtensionHost: Row.ExtensionHost,
			Transport: Row.Transport,
			Compile: Row.Compile.to_vec(),
			Axes: Row.Axes,
		});
	}

	if let Some(Row) = Find_Named(Name) {
		if !Row.Base.is_empty() {
			return Shape_Of(Row.Base);
		}
	}

	if let Some(Preset) = Preset_Shape(Name) {
		return Some(Shape {
			Shell: Preset.Shell,
			Workbench: Preset.Workbench,
			ExtensionHost: Preset.ExtensionHost,
			Transport: Preset.Transport,
			Compile: Preset.Compile,
			Axes: Preset.Axes,
		});
	}

	None
}

/// The representative Wind route id for each of the 23 route presets.
///
/// `ServerNode` maps to `R1` (the wired pure Node server route); `R33` is the
/// Headless route (`Workbench=None`), never a server workbench.
pub const Representative: [(&str, &str); 23] = [
	("Bundled", "R14"),
	("BundledVinegRPCWeb", "R49"),
	("Electron", "R7"),
	("Embedded", "R30"),
	("Grove", "R6"),
	("GroveWeb", "R18"),
	("Headless", "R33"),
	("HeadlessWorker", "R34"),
	("IPC", "R44"),
	("Minimal", "R31"),
	("Remote", "R12"),
	("Server", "R2"),
	("ServerBrowser", "R1"),
	("ServerNode", "R1"),
	("Sidecar", "R3"),
	("Sky", "R45"),
	("SkyVinegRPCWeb", "R46"),
	("Static", "R4"),
	("VinegRPC", "R47"),
	("VinegRPCWeb", "R48"),
	("Worker", "R10"),
	("WorkerBrowser", "R23"),
	("WorkerVinegRPCWeb", "R50"),
];

/// The representative Wind route id for one preset; unknown names fall back to
/// `R3`.
pub fn Representative_Of(Name: &str) -> &'static str {
	Representative
		.iter()
		.find(|Each| Each.0 == Name)
		.map(|Each| Each.1)
		.unwrap_or("R3")
}

/// Every route row `(Name, Policy)` in canonical order: the 52 numbered rows
/// then the 35 named rows.
pub fn Rows() -> Vec<(&'static str, PolicyKind::Enum)> {
	Const
		.iter()
		.map(|Row| (Row.ID, Row.Policy))
		.chain(Named_Rows.iter().map(|Row| (Row.Name, Row.Policy)))
		.collect()
}

/// Validates the canonical route table: unique identities, closed policies,
/// known bases, known presets and unique extra presets.
pub fn Validate() -> Result<(), String> {
	super::Dimension::Validate()?;

	for (Index, Row) in Const.iter().enumerate() {
		if Row.ID.is_empty()
			|| Row.Shell.is_empty()
			|| Row.Workbench.is_empty()
			|| Row.ExtensionHost.is_empty()
			|| Row.Transport.is_empty()
			|| Row.Compile.is_empty()
		{
			return Err(format!("route row {} has an empty field", Index));
		}

		if Const.iter().skip(Index + 1).any(|Each| Each.ID == Row.ID) {
			return Err(format!("duplicate route identity {}", Row.ID));
		}
	}

	for (Index, Row) in Named_Rows.iter().enumerate() {
		if Row.Name.is_empty() {
			return Err(format!("named route row {} has an empty name", Index));
		}

		if Named_Rows.iter().skip(Index + 1).any(|Each| Each.Name == Row.Name) {
			return Err(format!("duplicate named route {}", Row.Name));
		}

		if Const.iter().any(|Each| Each.ID == Row.Name) {
			return Err(format!(
				"named route {} shadows a numbered route",
				Row.Name
			));
		}

		if !Row.Base.is_empty() {
			if Find(Row.Base).is_none() {
				return Err(format!(
					"named route {} has unknown base {}",
					Row.Name, Row.Base
				));
			}

			if let Some(Base) = Find(Row.Base) {
				if Row.Policy != Base.Policy {
					return Err(format!(
						"named route {} policy {:?} disagrees with base route {} policy {:?}",
						Row.Name, Row.Policy, Row.Base, Base.Policy
					));
				}
			}
		} else if !super::Presets::Const.iter().any(|Each| Each.0 == Row.Name) {
			return Err(format!(
				"named route {} has no preset or base",
				Row.Name
			));
		}
	}

	for (Index, Row) in Extra_Presets.iter().enumerate() {
		if Row.Name.is_empty()
			|| Row.Shell.is_empty()
			|| Row.Workbench.is_empty()
			|| Row.ExtensionHost.is_empty()
			|| Row.Transport.is_empty()
			|| Row.Compile.is_empty()
		{
			return Err(format!("extra preset {} has an empty field", Index));
		}

		if super::Presets::Const.iter().any(|Each| Each.0 == Row.Name) {
			return Err(format!("extra preset {} shadows a preset", Row.Name));
		}

		if Extra_Presets
			.iter()
			.skip(Index + 1)
			.any(|Each| Each.Name == Row.Name)
		{
			return Err(format!("duplicate extra preset {}", Row.Name));
		}
	}

	for (Index, Row) in Representative.iter().enumerate() {
		if Row.0.is_empty() || Row.1.is_empty() {
			return Err(format!(
				"representative row {} has an empty field",
				Index
			));
		}

		if !super::Presets::Const.iter().any(|Each| Each.0 == Row.0) {
			return Err(format!(
				"representative row {} names an unknown preset",
				Row.0
			));
		}

		if Find(Row.1).is_none() {
			return Err(format!(
				"representative row {} names an unknown route {}",
				Row.0, Row.1
			));
		}

		if Representative.iter().skip(Index + 1).any(|Each| Each.0 == Row.0) {
			return Err(format!("duplicate representative preset {}", Row.0));
		}

		if let (Some(Preset), Some(Route)) = (
			super::Presets::Const.iter().find(|Each| Each.0 == Row.0),
			Find(Row.1),
		) {
			if Preset.3 != Route.ExtensionHost {
				return Err(format!(
					"representative row {}: preset ExtensionHost={} disagrees with route {} ExtensionHost={}",
					Row.0, Preset.3, Row.1, Route.ExtensionHost
				));
			}

			if Preset.2 == "Server" {
				let Server_Compile =
					Route.Compile.iter().any(|Each| *Each == "Server")
						&& !Route.Compile.iter().any(|Each| {
							matches!(*Each, "Static" | "IPC" | "ExtensionHost")
						});

				if Route.Workbench != "Server"
					|| Route.Transport != "ServerWS"
					|| !Server_Compile
				{
					return Err(format!(
						"representative row {}: a Server workbench preset must map to a Server route with Workbench=Server, ExtensionHost=ServerNode, Transport=ServerWS and Compile=Server (got {} Workbench={} ExtensionHost={} Transport={} Compile={})",
						Row.0,
						Row.1,
						Route.Workbench,
						Route.ExtensionHost,
						Route.Transport,
						Route.Compile.join(",")
					));
				}

				if Route.Status != "wired" {
					return Err(format!(
						"representative row {}: the Server workbench route {} must declare Status=wired (got {})",
						Row.0, Row.1, Route.Status
					));
				}
			}

			let Named = Named_Rows
				.iter()
				.find(|Each| Each.Base.is_empty() && Each.Name == Row.0);

			if let Some(Named) = Named {
				if Named.Policy != Route.Policy {
					return Err(format!(
						"representative row {}: named preset policy {:?} disagrees with representative route {} policy {:?}",
						Row.0, Named.Policy, Row.1, Route.Policy
					));
				}
			} else {
				return Err(format!(
					"representative row {}: preset has no named route row",
					Row.0
				));
			}
		}
	}

	for Preset in super::Presets::Const.iter() {
		if !Named_Rows
			.iter()
			.any(|Each| Each.Base.is_empty() && Each.Name == Preset.0)
		{
			return Err(format!("preset {} has no named route row", Preset.0));
		}

		if !Representative.iter().any(|Each| Each.0 == Preset.0) {
			return Err(format!(
				"preset {} has no representative route row",
				Preset.0
			));
		}
	}

	Ok(())
}
