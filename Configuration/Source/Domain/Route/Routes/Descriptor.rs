//! # Route::Routes::Descriptor: one numbered route row

/// One numbered route row: dimensions, typed axes, closed policy, lifecycle
/// status, title and notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Route identity (`R1`-`R50` or one `R24` variant).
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
	pub Axes: super::Axes::Struct,

	/// Closed route policy.
	pub Policy: super::PolicyKind::Enum,

	/// Lifecycle status (`wired`, `renderer`, `declared`, `legacy`,
	/// `deprecated`).
	pub Status: &'static str,

	/// One-line route title.
	pub Title: &'static str,

	/// Route notes and rationale.
	pub Notes: &'static str,
}
