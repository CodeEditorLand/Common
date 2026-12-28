//! # Route::Presets: named route presets

/// Named route presets, sorted by name.
///
/// The one authored table: Mountain's `Route::Table::Presets` and Water's
/// `Policy::Surface::RouteRecord::Constants::Presets` re-export it; Maintain's
/// `Build::Resolution::Route::Parse` reads this file. Mountain's
/// `Test/RouteGenerated.rs` pins each preset's dimensions against Water's
/// generated rows.
pub const Const:[(&str, &str, &str, &str, &str, &str); 23] = [
	(
		"Bundled",

		"Tauri",

		"Bundled",

		"CocoonNode",

		"TauriIPC",

		"Static,ExtensionHost",
	),

	(
		"BundledVinegRPCWeb",

		"Tauri",

		"Bundled",

		"CocoonNode",

		"VinegRPCWeb",

		"Static,ExtensionHost",
	),

	("Electron", "Electron", "Desktop", "ServerNode", "ElectronIPC", "Desktop"),

	(
		"Embedded",

		"Tauri",

		"Embedded",

		"CocoonNode",

		"TauriIPC",

		"Static,ExtensionHost",
	),

	(
		"Grove",

		"Tauri",

		"Static",

		"GroveWASM",

		"TauriIPC",

		"Static,ExtensionHost",
	),

	(
		"GroveWeb",

		"Browser",

		"Bundled",

		"GroveWASM",

		"WebSocketDirect",

		"Static,ExtensionHost",
	),

	(
		"Headless",

		"Node",

		"None",

		"CocoonNode",

		"WebSocketDirect",

		"ExtensionHost",
	),

	(
		"HeadlessWorker",

		"Node",

		"None",

		"WebWorker",

		"WebSocketDirect",

		"Static,ExtensionHostWorker",
	),

	("IPC", "Tauri", "Bundled", "CocoonNode", "TauriChannel", "IPC"),

	("Minimal", "Tauri", "Embedded", "None", "TauriIPC", "Static"),

	("Remote", "Tauri", "RemoteWeb", "ServerNode", "ServerWS", "Static"),

	("Server", "Tauri", "Server", "ServerNode", "ServerWS", "Server"),

	("ServerBrowser", "Browser", "Server", "ServerNode", "ServerWS", "Server"),

	("ServerNode", "Node", "Server", "ServerNode", "ServerWS", "Server"),

	(
		"Sidecar",

		"Tauri",

		"Static",

		"CocoonNode",

		"TauriIPC",

		"Static,ExtensionHost",
	),

	("Sky", "Tauri", "Sky", "CocoonNode", "TauriIPC", "Static,ExtensionHost"),

	(
		"SkyVinegRPCWeb",

		"Tauri",

		"Sky",

		"CocoonNode",

		"VinegRPCWeb",

		"Static,ExtensionHost",
	),

	("Static", "Tauri", "Static", "None", "TauriIPC", "Static"),

	(
		"VinegRPC",

		"Tauri",

		"Static",

		"CocoonNode",

		"VinegRPC",

		"Static,ExtensionHost",
	),

	(
		"VinegRPCWeb",

		"Tauri",

		"Static",

		"CocoonNode",

		"VinegRPCWeb",

		"Static,ExtensionHost",
	),

	(
		"Worker",

		"Tauri",

		"Static",

		"WebWorker",

		"TauriIPC",

		"Static,ExtensionHostWorker",
	),

	(
		"WorkerBrowser",

		"Browser",

		"Bundled",

		"WebWorker",

		"WebSocketDirect",

		"Static,ExtensionHostWorker",
	),

	(
		"WorkerVinegRPCWeb",

		"Tauri",

		"Static",

		"WebWorker",

		"VinegRPCWeb",

		"Static,ExtensionHostWorker",
	),
];
