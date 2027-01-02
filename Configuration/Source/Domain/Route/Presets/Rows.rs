//! # Route::Presets::Rows: the one authored route preset, alias and extra-preset row table

/// The one authored route preset, alias and extra-preset row table.
pub const Const: [super::Row::Struct; 37] = [
	super::Row::Struct {
		Name: "Server",

		Kind: super::Kind::Enum::Preset,

		Shell: "Tauri",

		Workbench: "Server",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Server"],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Disabled,

		Base: "",

		Representative: "R2",
	},

	super::Row::Struct {
		Name: "ServerBrowser",

		Kind: super::Kind::Enum::Preset,

		Shell: "Browser",

		Workbench: "Server",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Server"],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Disabled,

		Base: "",

		Representative: "R1",
	},

	super::Row::Struct {
		Name: "ServerNode",

		Kind: super::Kind::Enum::Preset,

		Shell: "Node",

		Workbench: "Server",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Server"],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Disabled,

		Base: "",

		Representative: "R1",
	},

	super::Row::Struct {
		Name: "Static",

		Kind: super::Kind::Enum::Preset,

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "None",

		Transport: "TauriIPC",

		Compile: &["Static"],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Disabled,

		Base: "",

		Representative: "R4",
	},

	super::Row::Struct {
		Name: "Sidecar",

		Kind: super::Kind::Enum::Preset,

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "R3",
	},

	super::Row::Struct {
		Name: "Sky",

		Kind: super::Kind::Enum::Preset,

		Shell: "Tauri",

		Workbench: "Sky",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "R45",
	},

	super::Row::Struct {
		Name: "Bundled",

		Kind: super::Kind::Enum::Preset,

		Shell: "Tauri",

		Workbench: "Bundled",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "R14",
	},

	super::Row::Struct {
		Name: "Embedded",

		Kind: super::Kind::Enum::Preset,

		Shell: "Tauri",

		Workbench: "Embedded",

		ExtensionHost: "CocoonNode",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "R30",
	},

	super::Row::Struct {
		Name: "Electron",

		Kind: super::Kind::Enum::Preset,

		Shell: "Electron",

		Workbench: "Desktop",

		ExtensionHost: "ServerNode",

		Transport: "ElectronIPC",

		Compile: &["Desktop"],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "R7",
	},

	super::Row::Struct {
		Name: "Grove",

		Kind: super::Kind::Enum::Preset,

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "GroveWASM",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Disabled,

		Base: "",

		Representative: "R6",
	},

	super::Row::Struct {
		Name: "GroveWeb",

		Kind: super::Kind::Enum::Preset,

		Shell: "Browser",

		Workbench: "Bundled",

		ExtensionHost: "GroveWASM",

		Transport: "WebSocketDirect",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Disabled,

		Base: "",

		Representative: "R18",
	},

	super::Row::Struct {
		Name: "IPC",

		Kind: super::Kind::Enum::Preset,

		Shell: "Tauri",

		Workbench: "Bundled",

		ExtensionHost: "CocoonNode",

		Transport: "TauriChannel",

		Compile: &["IPC"],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "R44",
	},

	super::Row::Struct {
		Name: "Minimal",

		Kind: super::Kind::Enum::Preset,

		Shell: "Tauri",

		Workbench: "Embedded",

		ExtensionHost: "None",

		Transport: "TauriIPC",

		Compile: &["Static"],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "R31",
	},

	super::Row::Struct {
		Name: "Worker",

		Kind: super::Kind::Enum::Preset,

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "WebWorker",

		Transport: "TauriIPC",

		Compile: &["Static", "ExtensionHostWorker"],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Disabled,

		Base: "",

		Representative: "R10",
	},

	super::Row::Struct {
		Name: "WorkerBrowser",

		Kind: super::Kind::Enum::Preset,

		Shell: "Browser",

		Workbench: "Bundled",

		ExtensionHost: "WebWorker",

		Transport: "WebSocketDirect",

		Compile: &["Static", "ExtensionHostWorker"],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Disabled,

		Base: "",

		Representative: "R23",
	},

	super::Row::Struct {
		Name: "VinegRPC",

		Kind: super::Kind::Enum::Preset,

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "VinegRPC",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "R47",
	},

	super::Row::Struct {
		Name: "VinegRPCWeb",

		Kind: super::Kind::Enum::Preset,

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "CocoonNode",

		Transport: "VinegRPCWeb",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "R48",
	},

	super::Row::Struct {
		Name: "SkyVinegRPCWeb",

		Kind: super::Kind::Enum::Preset,

		Shell: "Tauri",

		Workbench: "Sky",

		ExtensionHost: "CocoonNode",

		Transport: "VinegRPCWeb",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "R46",
	},

	super::Row::Struct {
		Name: "BundledVinegRPCWeb",

		Kind: super::Kind::Enum::Preset,

		Shell: "Tauri",

		Workbench: "Bundled",

		ExtensionHost: "CocoonNode",

		Transport: "VinegRPCWeb",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "R49",
	},

	super::Row::Struct {
		Name: "WorkerVinegRPCWeb",

		Kind: super::Kind::Enum::Preset,

		Shell: "Tauri",

		Workbench: "Static",

		ExtensionHost: "WebWorker",

		Transport: "VinegRPCWeb",

		Compile: &["Static", "ExtensionHostWorker"],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Disabled,

		Base: "",

		Representative: "R50",
	},

	super::Row::Struct {
		Name: "Remote",

		Kind: super::Kind::Enum::Preset,

		Shell: "Tauri",

		Workbench: "RemoteWeb",

		ExtensionHost: "ServerNode",

		Transport: "ServerWS",

		Compile: &["Static"],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Remote,

		Base: "",

		Representative: "R12",
	},

	super::Row::Struct {
		Name: "NodeBridge",

		Kind: super::Kind::Enum::Alias,

		Shell: "",

		Workbench: "",

		ExtensionHost: "",

		Transport: "",

		Compile: &[],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Bridge,

		Base: "R24-NodeBridge",

		Representative: "",
	},

	super::Row::Struct {
		Name: "RustParent",

		Kind: super::Kind::Enum::Alias,

		Shell: "",

		Workbench: "",

		ExtensionHost: "",

		Transport: "",

		Compile: &[],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Loopback,

		Base: "R24-RustParent",

		Representative: "",
	},

	super::Row::Struct {
		Name: "Headless",

		Kind: super::Kind::Enum::Preset,

		Shell: "Node",

		Workbench: "None",

		ExtensionHost: "CocoonNode",

		Transport: "WebSocketDirect",

		Compile: &["ExtensionHost"],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "R33",
	},

	super::Row::Struct {
		Name: "HeadlessWorker",

		Kind: super::Kind::Enum::Preset,

		Shell: "Node",

		Workbench: "None",

		ExtensionHost: "WebWorker",

		Transport: "WebSocketDirect",

		Compile: &["Static", "ExtensionHostWorker"],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Disabled,

		Base: "",

		Representative: "R34",
	},

	super::Row::Struct {
		Name: "MultiWindow",

		Kind: super::Kind::Enum::Alias,

		Shell: "",

		Workbench: "",

		ExtensionHost: "",

		Transport: "",

		Compile: &[],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Loopback,

		Base: "R35",

		Representative: "",
	},

	super::Row::Struct {
		Name: "MultiWorkspace",

		Kind: super::Kind::Enum::Alias,

		Shell: "",

		Workbench: "",

		ExtensionHost: "",

		Transport: "",

		Compile: &[],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Loopback,

		Base: "R36",

		Representative: "",
	},

	super::Row::Struct {
		Name: "MultiHost",

		Kind: super::Kind::Enum::Alias,

		Shell: "",

		Workbench: "",

		ExtensionHost: "",

		Transport: "",

		Compile: &[],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Loopback,

		Base: "R37",

		Representative: "",
	},

	super::Row::Struct {
		Name: "Portable",

		Kind: super::Kind::Enum::Alias,

		Shell: "",

		Workbench: "",

		ExtensionHost: "",

		Transport: "",

		Compile: &[],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Loopback,

		Base: "R39",

		Representative: "",
	},

	super::Row::Struct {
		Name: "Offline",

		Kind: super::Kind::Enum::Alias,

		Shell: "",

		Workbench: "",

		ExtensionHost: "",

		Transport: "",

		Compile: &[],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Loopback,

		Base: "R40",

		Representative: "",
	},

	super::Row::Struct {
		Name: "HotReload",

		Kind: super::Kind::Enum::Alias,

		Shell: "",

		Workbench: "",

		ExtensionHost: "",

		Transport: "",

		Compile: &[],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Loopback,

		Base: "R41",

		Representative: "",
	},

	super::Row::Struct {
		Name: "Smoke",

		Kind: super::Kind::Enum::Alias,

		Shell: "",

		Workbench: "",

		ExtensionHost: "",

		Transport: "",

		Compile: &[],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Loopback,

		Base: "R42",

		Representative: "",
	},

	super::Row::Struct {
		Name: "WebWorker",

		Kind: super::Kind::Enum::Alias,

		Shell: "",

		Workbench: "",

		ExtensionHost: "",

		Transport: "",

		Compile: &[],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Disabled,

		Base: "R10",

		Representative: "",
	},

	super::Row::Struct {
		Name: "GroveWASM",

		Kind: super::Kind::Enum::Alias,

		Shell: "",

		Workbench: "",

		ExtensionHost: "",

		Transport: "",

		Compile: &[],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Disabled,

		Base: "R6",

		Representative: "",
	},

	super::Row::Struct {
		Name: "InProcess",

		Kind: super::Kind::Enum::Alias,

		Shell: "",

		Workbench: "",

		ExtensionHost: "",

		Transport: "",

		Compile: &[],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Loopback,

		Base: "R32",

		Representative: "",
	},

	super::Row::Struct {
		Name: "Legacy",

		Kind: super::Kind::Enum::ExtraPreset,

		Shell: "Tauri",

		Workbench: "Sky",

		ExtensionHost: "CocoonNode",

		Transport: "TauriEvents",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::super::Routes::Axes::Struct::None,

		Policy: super::super::Routes::PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "",
	},

	super::Row::Struct {
		Name: "Offline",

		Kind: super::Kind::Enum::ExtraPreset,

		Shell: "Browser",

		Workbench: "Bundled",

		ExtensionHost: "CocoonNode",

		Transport: "None",

		Compile: &["Static", "ExtensionHost"],

		Axes: super::super::Routes::Axes::Struct { Hosts: "", Windows: "", Workspace: "", Offline: true },

		Policy: super::super::Routes::PolicyKind::Enum::Loopback,

		Base: "",

		Representative: "",
	},

];
