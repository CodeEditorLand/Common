//! # Route::Dimension: the one closed enum family for the route dimensions
//!
//! ## Contract
//!
//! - `Shell::Enum` (`Tauri`, `Browser`, `Node`, `Electron`), `Workbench::Enum`
//!   (`Server`, `Static`, `Bundled`, `Sky`, `Desktop`, `None`, `Embedded`,
//!   `RemoteWeb`), `ExtensionHost::Enum` (`ServerNode`, `CocoonNode`,
//!   `GroveWASM`, `WebWorker`, `None`, `CocoonInProcess`), `Transport::Enum`
//!   (`ServerWS`, `TauriIPC`, `TauriChannel`, `TauriEvents`, `WebSocketDirect`,
//!   `VinegRPC`, `VinegRPCWeb`, `ElectronIPC`, `None`) and `Compile::Enum`
//!   (`Server`, `Static`, `ExtensionHost`, `ExtensionHostWorker`, `IPC`,
//!   `Desktop`) are the one closed route dimension families, declared through
//!   `Carrier::Define_Closed_Module!` with canonical `ALL`, `As_Str` and
//!   `From_Str`.
//! - `Dimensions::{Shells,Workbenches,ExtensionHosts,Transports,Compiles}` are
//!   the ordered projections of these enums; Mountain's `Route::Dimension::*`
//!   re-exports the enums and delegates its spelling helpers; Water's
//!   route-grid constants derive from `Dimensions`; Wind's TypeScript dimension
//!   types are projected by `Route::Project`.
//! - `Validate()` proves every authored route, preset, extra preset and shell
//!   variant dimension and `Compile` atom parses through the closed enum families.
//!
//! ## Limits
//!
//! - Declaration and validation only; route resolution stays in Mountain and
//!   policy resolution stays in Vine.

Carrier::Define_Closed_Module!(Shell, Tauri, Browser, Node, Electron);

Carrier::Define_Closed_Module!(
	Workbench, Server, Static, Bundled, Sky, Desktop, None, Embedded, RemoteWeb
);

Carrier::Define_Closed_Module!(
	ExtensionHost,
	ServerNode,
	CocoonNode,
	GroveWASM,
	WebWorker,
	None,
	CocoonInProcess
);

Carrier::Define_Closed_Module!(
	Transport,
	ServerWS,
	TauriIPC,
	TauriChannel,
	TauriEvents,
	WebSocketDirect,
	VinegRPC,
	VinegRPCWeb,
	ElectronIPC,
	None
);

Carrier::Define_Closed_Module!(
	Compile,
	Server,
	Static,
	ExtensionHost,
	ExtensionHostWorker,
	IPC,
	Desktop
);

/// Validates that every authored route, preset and extra preset dimension is a
/// member of the closed enum families.
pub fn Validate() -> Result<(), String> {
	let Check = |Label: &str, Value: &str, Known: bool| -> Result<(), String> {
		match Known {
			true => Ok(()),

			false => {
				Err(format!(
					"route {Label} value `{Value}` is not a member of Common::Domain::Route::Dimension"
				))
			},
		}
	};

	for Row in super::Routes::Const::Const.iter() {
		Check("Shell", Row.Shell, Shell::Enum::From_Str(Row.Shell).is_some())?;

		Check(
			"Workbench",
			Row.Workbench,
			Workbench::Enum::From_Str(Row.Workbench).is_some(),
		)?;

		Check(
			"ExtensionHost",
			Row.ExtensionHost,
			ExtensionHost::Enum::From_Str(Row.ExtensionHost).is_some(),
		)?;

		Check(
			"Transport",
			Row.Transport,
			Transport::Enum::From_Str(Row.Transport).is_some(),
		)?;

		for Atom in Row.Compile {
			Check("Compile", Atom, Compile::Enum::From_Str(Atom).is_some())?;
		}
	}

	for Row in super::Routes::Extra_Presets::Const.iter() {
		Check("Shell", Row.Shell, Shell::Enum::From_Str(Row.Shell).is_some())?;

		Check(
			"Workbench",
			Row.Workbench,
			Workbench::Enum::From_Str(Row.Workbench).is_some(),
		)?;

		Check(
			"ExtensionHost",
			Row.ExtensionHost,
			ExtensionHost::Enum::From_Str(Row.ExtensionHost).is_some(),
		)?;

		Check(
			"Transport",
			Row.Transport,
			Transport::Enum::From_Str(Row.Transport).is_some(),
		)?;

		for Atom in Row.Compile {
			Check("Compile", Atom, Compile::Enum::From_Str(Atom).is_some())?;
		}
	}

	for Preset in super::Presets::Const::Const.iter() {
		Check("Shell", Preset.Shell, Shell::Enum::From_Str(Preset.Shell).is_some())?;

		Check(
			"Workbench",
			Preset.Workbench,
			Workbench::Enum::From_Str(Preset.Workbench).is_some(),
		)?;

		Check(
			"ExtensionHost",
			Preset.ExtensionHost,
			ExtensionHost::Enum::From_Str(Preset.ExtensionHost).is_some(),
		)?;

		Check(
			"Transport",
			Preset.Transport,
			Transport::Enum::From_Str(Preset.Transport).is_some(),
		)?;

		for Atom in Preset.Compile {
			Check("Compile", Atom, Compile::Enum::From_Str(Atom).is_some())?;
		}
	}

	Ok(())
}
